// L'éclairage du moteur, à inclure dans un fragment shader : Blinn-Phong, avec le métal et la rugosité des matériaux.
//
//     #extension GL_GOOGLE_include_directive : require
//     #define LIGHTING_BINDING 3
//     #include "lighting.glsl"
//
// Le buffer vient de `oxydoras_core::rendering::push_lighting`. Il est dans le set 0, sauf si LIGHTING_SET est défini aussi.
//
// Après une modification ici, recompiler tous les shaders qui incluent ce fichier.
//
// OÙ TROUVER QUOI
//
// Le calcul répond à deux questions, chacune dans sa fonction :
//
// - `incoming_light` : combien de lumière arrive, et d'où ? Seule cette fonction dépend du type de lumière.
//       soleil       le `if (is_directional)` : la même lumière partout
//       ampoule      la suite, où `cone` vaut toujours 1
//       projecteur   la même suite, où `cone` faiblit vers le bord, puis s'annule
//       atténuation  window * window / square_distance
//
// - `reflected_light` : combien en repart vers la caméra ? Le même calcul pour toutes les lumières.
//       ambiant      ambient_light * base_color, une seule fois, avant la boucle
//       diffus       light * facing * diffuse_color
//       spéculaire   light * facing * specular_color * highlight
//
// `mapped_normal` se place avant : elle penche la normale d'une surface qui a une normal map.
//
// PAR RAPPORT À L'ANCIEN MOTEUR (`geometry_shader.frag`, sur la branche `import-old-code`)
//
// Le modèle est le même, Blinn-Phong. `phong_directional`, `phong_point` et `phong_spot` y refaisaient chacune tout le calcul : ici, leur partie
// commune n'est écrite qu'une fois. L'image change un peu :
//
// - l'ambiant est ajouté une fois pour la scène, au lieu d'une fois par lumière ;
// - l'atténuation suit 1 / distance², avec une portée, au lieu de trois coefficients ;
// - `shininess` vient d'une autre formule : pour une rugosité de 0,5, 30 au lieu de 64, donc un reflet plus large ;
// - le reflet d'une surface lisse est plus fort (`peak`), et faiblit quand la lumière arrive de biais (`facing`) ;
// - le bord du cône suit une autre courbe que `smoothstep`.
//
// Pas encore repris : l'occlusion ambiante, les textures de métal, de rugosité et d'émission, et la transparence.

#ifndef LIGHTING_GLSL
#define LIGHTING_GLSL

#ifndef LIGHTING_SET
#define LIGHTING_SET 0
#endif

// Même disposition que `GpuLight`, dans `lighting.rs`.
struct Light {
    vec3 position;
    float inverse_square_range;
    vec3 color; // intensité comprise
    float cone_scale;
    vec3 direction; // vers où elle éclaire
    float cone_offset;
    uint is_directional;
};

layout(std430, set = LIGHTING_SET, binding = LIGHTING_BINDING) readonly buffer Lighting {
    vec3 camera_position;
    uint light_count;
    vec3 ambient_light;
    Light lights[];
} lighting;

// Le point à éclairer. Tout est dans le repère du monde.
struct Surface {
    vec3 position;
    vec3 normal; // pas forcément de longueur 1
    vec3 base_color;
    float metallic;
    float roughness;
};

// La normale d'une surface qui a une normal map, à mettre dans `Surface`. Tout est dans le repère du monde, sauf `texel`, la couleur lue dans la
// normal map : elle est écrite par rapport à la texture.
vec3 mapped_normal(vec3 normal, vec4 tangent, vec3 texel) {
    // De 0..1 à -1..1. 128 sur 255 donne exactement zéro.
    vec3 tilt = texel * (255.0 / 127.0) - 128.0 / 127.0;
    // La droite de la texture, son haut, et l'extérieur. On ne leur rend pas leur longueur de 1 ici : Blender ne le fait pas non plus quand il crée
    // la normal map, et ces deux calculs doivent s'annuler.
    vec3 up = cross(normal, tangent.xyz) * tangent.w;
    return normalize(tangent.xyz * tilt.x + up * tilt.y + normal * tilt.z);
}

// La lumière qui arrive en un point. `to_light` reçoit la direction d'où elle vient.
vec3 incoming_light(Light light, vec3 position, out vec3 to_light) {
    if (light.is_directional != 0) {
        to_light = -light.direction;
        return light.color;
    }
    vec3 offset = light.position - position;
    // Jamais zéro : une surface qui touche l'ampoule donnerait une division par zéro.
    float square_distance = max(dot(offset, offset), 0.0001);
    to_light = offset * inversesqrt(square_distance);

    // Deux fois plus loin, quatre fois moins de lumière. Cette loi n'atteint jamais zéro : `window` l'y amène en douceur, à la portée. À la
    // moitié du trajet, elle enlève encore moins de 15 % de la lumière.
    float portion = square_distance * light.inverse_square_range;
    float window = clamp(1.0 - portion * portion, 0.0, 1.0);

    // 1 dans le cône, 0 en dehors. Toujours 1 pour une ampoule.
    float cone = clamp(dot(-to_light, light.direction) * light.cone_scale + light.cone_offset, 0.0, 1.0);

    return light.color * (window * window * cone * cone / square_distance);
}

// La lumière que la surface renvoie vers la caméra, sans celle qu'elle émet elle-même.
vec3 reflected_light(Surface surface) {
    // Entre les sommets d'un triangle, le mélange des normales les raccourcit.
    vec3 normal = normalize(surface.normal);
    vec3 to_camera = normalize(lighting.camera_position - surface.position);

    // Un métal n'a pas de couleur mate, et ses reflets ont sa couleur. Le reste a des reflets blancs, de 4 % environ.
    vec3 diffuse_color = surface.base_color * (1.0 - surface.metallic);
    vec3 specular_color = mix(vec3(0.04), surface.base_color, surface.metallic);

    // La rugosité donne la taille du reflet : 0 pour une surface mate, plus de 2000 pour un miroir.
    float spread = clamp(surface.roughness * surface.roughness, 0.03, 1.0);
    float shininess = 2.0 / (spread * spread) - 2.0;
    // Un reflet plus petit doit être plus fort, car il renvoie autant de lumière. Sans cela, une surface lisse paraîtrait éteinte.
    float peak = (shininess + 8.0) / 8.0;

    vec3 result = lighting.ambient_light * surface.base_color;
    for (uint index = 0; index < lighting.light_count; index++) {
        vec3 to_light;
        vec3 light = incoming_light(lighting.lights[index], surface.position, to_light);

        // Une surface de biais reçoit moins de lumière, et de dos, aucune.
        float facing = max(dot(normal, to_light), 0.0);

        // L'idée de Blinn : le reflet est le plus fort quand la normale est à mi-chemin entre la lumière et la caméra. Exactement opposées, elles
        // n'ont pas de milieu : le petit nombre évite de normaliser un vecteur nul.
        vec3 halfway = normalize(to_light + to_camera + normal * 0.00001);
        // Au moins un petit nombre ici aussi : GLSL ne définit pas `pow(0, 0)`.
        float highlight = pow(max(dot(normal, halfway), 0.00001), shininess) * peak;

        result += light * facing * (diffuse_color + specular_color * highlight);
    }
    return result;
}

#endif

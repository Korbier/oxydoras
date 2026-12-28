// Un point d'une surface, prêt à être éclairé. `material.glsl` le remplit, `lighting.glsl` l'éclaire : tous deux incluent ce fichier.
//
// Après une modification ici, recompiler tous les shaders qui incluent l'un des trois.

#ifndef SURFACE_GLSL
#define SURFACE_GLSL

// Tout est dans le repère du monde.
struct Surface {
    vec3 position;
    vec3 normal; // pas forcément de longueur 1
    vec3 base_color;
    float metallic;
    float roughness;
    float occlusion; // la part de lumière ambiante qui arrive jusqu'ici : 1 à découvert, 0 au fond d'un trou
    vec3 emissive; // la lumière qu'elle émet elle-même
    float opacity; // 1 si elle cache ce qui est derrière, 0 si elle est invisible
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

#endif

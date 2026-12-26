#version 450

struct Material {
    vec3 base_color;
    float metallic;
    vec3 emissive;
    float roughness;
    uint base_color_texture;
};

layout(std430, set = 0, binding = 0) readonly buffer Materials {
    Material materials[];
};

layout(location = 0) flat in uint material_index;

layout(location = 0) out vec4 pixel;

void main() {
    // Une ligne de l'image par champ, pour les vérifier tous.
    Material material = materials[material_index];
    vec3 rows[3] = vec3[](material.base_color, material.emissive, vec3(material.metallic, material.roughness, 0.0));
    pixel = vec4(rows[int(gl_FragCoord.y)], 1.0);
}

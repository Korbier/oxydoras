#version 450
#extension GL_EXT_nonuniform_qualifier : enable

struct GpuMaterial {
    vec4 base_color;
    vec4 emissive_factor_color;
    uint albedo_texture_index;
    uint emissive_texture_index;
    uint normal_map_texture_index;
    uint metallic_roughness_texture_index;
    uint occlusion_texture_index;
    float metallic_factor;
    float roughness_factor;
    float occlusion_strength_factor;
    float alpha_cutoff_factor;
    float _pad0;
    float _pad1;
    float _pad2;

};

layout(std430, set = 0, binding = 0) readonly buffer GpuMaterialBuffer {
    GpuMaterial materials[];
} material_registry;

layout(set = 0, binding = 1) uniform sampler2D textures[];

layout(push_constant) uniform PushConstants {
    mat4 model_matrix;
    uint material_index;
} pushConstants;

layout(location = 0) in vec2 inTextureCoord;
layout(location = 0) out vec4 outColor;

void main() {
    GpuMaterial material = material_registry.materials[pushConstants.material_index];
    outColor = texture(textures[nonuniformEXT(material.albedo_texture_index)], inTextureCoord);

    //if (pushConstants.material_index == 0) {
    //    outColor = vec4(1, 0, 0, 1);
    //} else {
    //    outColor = vec4(0, 1, 0, 1);
    //}


}
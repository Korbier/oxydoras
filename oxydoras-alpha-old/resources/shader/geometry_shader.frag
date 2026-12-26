#version 450
#extension GL_EXT_nonuniform_qualifier : enable

struct GpuMaterial {

    uint properties;
    uint textures;
    uint albedo_texture_index;
    uint normal_map_texture_index;

    uint emissive_texture_index;
    uint metallic_roughness_ao_texture_index; // ORM : occlusion (R), roughness (G), metallic (B)
    float metallic_factor;
    float roughness_factor;

    vec4 base_color;

    vec4 emissive_factor_color;

    float occlusion_strength_factor; // 0 = pas d'occlusion
    float alpha_cutoff_factor;
    float _pad0;
    float _pad1;

};

struct DirectionalLight {
    uint properties;
    float intensity;
    uint _pad_0;
    uint _pad_1;
    vec4 color;
    vec4 direction;
};

struct PointLight {
    uint properties;
    float intensity;
    uint _pad_0;
    uint _pad_1;
    vec4 color;
    vec4 attenuation; // x = constant, y = linear, z = quadratic
    vec4 position;
};

struct SpotLight {
    uint properties;
    float intensity;
    float inner_cutoff;
    float outer_cutoff;
    vec4 color;
    vec4 attenuation; // x = constant, y = linear, z = quadratic
    vec4 position;
    vec4 direction;
};

const float AMBIENT_STRENGTH = 0.2;

const uint TEXTURE_ALBEDO             = 1u << 0;
const uint TEXTURE_EMISSIVE           = 1u << 1;
const uint TEXTURE_NORMAL_MAP         = 1u << 2;
const uint TEXTURE_METALLIC_ROUGHNESS_AO = 1u << 3;

const uint MATERIAL_ALPHA_MASK  = 1u << 0;
const uint MATERIAL_ALPHA_BLEND = 1u << 1;

const uint LIGHT_VISIBLE = 1u << 0;

/** IN and OUT variables **/
layout(location = 0) in vec3 in_world_position;
layout(location = 1) in vec2 in_texture;
layout(location = 2) in vec3 in_world_normal;
layout(location = 3) in mat3 in_tbn_matrix;
layout(location = 6) flat in uint in_material_index;

layout(location = 0) out vec4 out_color;

layout(std430, set = 0, binding = 0) readonly buffer GpuMaterialBuffer {
    GpuMaterial materials[];
} material_registry;

layout(set = 0, binding = 1) uniform sampler2D textures[];

layout(set = 1, binding = 0) uniform Globals {
    mat4 projection_perspective;
    mat4 projection_orthographic;
    mat4 view;
    vec4 camera_position;
} globals;

layout(std140, set=2, binding=0) uniform Lights {
    float directional_count;
    float point_count;
    float spot_count;
    float pad_0;
} lights;

layout(std430, set=2, binding=1) readonly buffer DirectionalLights {
    DirectionalLight lights[];
} directionalLights;

layout(std430, set=2, binding=2) readonly buffer PointLights {
    PointLight lights[];
} pointLights;

layout(std430, set=2, binding=3) readonly buffer SpotLights {
    SpotLight lights[];
} spotLights;

bool hasProperty(uint properties, uint property_to_check) {
    return (properties & property_to_check) != 0u;
}

bool hasTexture(GpuMaterial material, uint component) {
    return hasProperty(material.textures, component);
}

vec4 phong_directional(vec3 n_world_normal, vec3 world_position, vec4 albedo, float shininess, float metallic, float ao, DirectionalLight light ) {

    vec4 lightColor = light.color * light.intensity;

    vec4 ambientColor  = ao * lightColor * albedo * AMBIENT_STRENGTH;

    vec3 light_direction = normalize(-light.direction.xyz);
    float diff = max( dot(n_world_normal, light_direction), 0.0 );
    vec4 diffuseColor = lightColor * albedo * diff * (1.0 - metallic);

    vec3 view_direction  = normalize(globals.camera_position.xyz - world_position);
    vec3 halfway         = normalize(light_direction + view_direction);
    float shiny          = max(shininess, 1.0);
    float spec           = pow(max(dot(n_world_normal, halfway), 0.0), shiny);
    spec                 *= smoothstep(0.0, 0.1, dot(n_world_normal, light_direction));
    //spec                *= step(0.0, dot(n_world_normal, light_direction));
    vec3 specular_color = mix(vec3(0.04), albedo.rgb, metallic);
    vec4 specularColor = vec4(lightColor.rgb * specular_color * spec, 0.0);

    return ambientColor + diffuseColor + specularColor;

}

vec4 phong_directionals(vec3 n_world_normal, vec3 world_position, vec4 albedo, float shininess, float metallic, float ao) {
    vec4 color = vec4(0.0f);
    for (uint i = 0; i < uint(lights.directional_count); i++ ) {
        if (hasProperty(directionalLights.lights[i].properties, LIGHT_VISIBLE)) {
            color += phong_directional(n_world_normal, world_position, albedo, shininess, metallic, ao, directionalLights.lights[i]);
        }
    }
    return color;
}

vec4 phong_point(vec3 n_world_normal, vec3 world_position, vec4 albedo, float shininess, float metallic, float ao, PointLight light) {

    vec4 lightColor = light.color * light.intensity;

    //Ambient
    vec4 ambientColor  = ao * lightColor * albedo * AMBIENT_STRENGTH;

    //Diffuse
    vec3 light_direction = normalize(light.position.xyz - world_position);
    float diff            = max(dot(n_world_normal, light_direction), 0.0);
    vec4 diffuseColor     = lightColor * albedo * diff * (1.0 - metallic);

    //Specular
    vec3 view_direction  = normalize(globals.camera_position.xyz - world_position);
    vec3 halfway         = normalize(light_direction + view_direction);
    float shiny          = max(shininess, 1.0);
    float spec           = pow(max(dot(n_world_normal, halfway), 0.0), shiny);
    spec *= smoothstep(0.0, 0.1, dot(n_world_normal, light_direction));
    //spec                *= step(0.0, dot(n_world_normal, light_direction));
    vec3 specular_color = mix(vec3(0.04), albedo.rgb, metallic);
    vec4 specularColor   = vec4(lightColor.rgb * specular_color * spec, 0.0);

    //Attenuation
    float distance       = length(light.position.xyz - world_position);
    float attenuation    = 1.0 / (light.attenuation.x + light.attenuation.y * distance + light.attenuation.z * (distance * distance));

    return ambientColor * attenuation + diffuseColor * attenuation + specularColor * attenuation;

}

vec4 phong_points(vec3 n_world_normal, vec3 world_position, vec4 albedo, float shininess, float metallic, float ao) {
    vec4 color = vec4(0.0f);
    for (uint i = 0; i < uint(lights.point_count); i++ ) {
        if (hasProperty(pointLights.lights[i].properties, LIGHT_VISIBLE)) {
            color += phong_point(n_world_normal, world_position, albedo, shininess, metallic, ao, pointLights.lights[i]);
        }
    }
    return color;
}

vec4 phong_spot(vec3 n_world_normal, vec3 world_position, vec4 albedo, float shininess, float metallic, float ao, SpotLight light) {

    vec4 lightColor = light.color * light.intensity;

    // Ambient
    vec4 ambientColor = ao * lightColor * albedo * AMBIENT_STRENGTH;

    // Light direction
    vec3 light_dir = normalize(light.position.xyz - world_position);
    float diff = max(dot(n_world_normal, light_dir), 0.0);
    vec4 diffuseColor = lightColor * albedo * diff * (1.0 - metallic);

    // Specular
    vec3 view_dir = normalize(globals.camera_position.xyz - world_position);
    vec3 halfway = normalize(light_dir + view_dir);
    float shiny = max(shininess, 1.0);
    float spec = pow(max(dot(n_world_normal, halfway), 0.0), shiny);
    spec *= smoothstep(0.0, 0.1, dot(n_world_normal, light_dir));
    //spec *= step(0.0, dot(n_world_normal, light_dir));
    vec3 specular_color = mix(vec3(0.04), albedo.rgb, metallic);
    vec4 specularColor = vec4(lightColor.rgb * specular_color * spec, 0.0);

    // Attenuation
    float distance = length(light.position.xyz - world_position);
    float attenuation = 1.0 / (light.attenuation.x + light.attenuation.y * distance + light.attenuation.z * (distance * distance));

    // Spot effect
    float theta = dot(normalize(light.position.xyz - world_position), normalize(-light.direction.xyz));
    float spot_factor = smoothstep(light.outer_cutoff, light.inner_cutoff, theta);

    return (ambientColor + diffuseColor + specularColor) * spot_factor * attenuation;
}

vec4 phong_spots(vec3 n_world_normal, vec3 world_position, vec4 albedo, float shininess, float metallic, float ao) {
    vec4 color = vec4(0.0f);
    for (uint i = 0; i < uint(lights.spot_count); i++ ) {
        if (hasProperty(spotLights.lights[i].properties, LIGHT_VISIBLE)) {
            color += phong_spot(n_world_normal, world_position, albedo, shininess, metallic, ao, spotLights.lights[i]);
        }
    }
    return color;
}

void main() {

    GpuMaterial material = material_registry.materials[in_material_index];

    vec4 final_color = vec4(0.0f);

    //Albedo
    vec4 albedo = material.base_color;
    if (hasTexture(material, TEXTURE_ALBEDO)) {
        albedo *= texture(textures[nonuniformEXT(material.albedo_texture_index)], in_texture);
    }

    if (hasProperty(material.properties, MATERIAL_ALPHA_MASK) && albedo.a < material.alpha_cutoff_factor) {
        discard;
    }

    // Normal mapping
    vec3 fragment_world_normal = normalize(in_world_normal);
    if (hasTexture(material, TEXTURE_NORMAL_MAP)) {
        vec3 normal = texture(textures[nonuniformEXT(material.normal_map_texture_index)], in_texture).rgb;
        fragment_world_normal = normalize(in_tbn_matrix * (normal * 2.0 - 1.0));
    }

    // Roughness → Phong shininess: roughness=0 (smooth) → high shininess, roughness=1 (rough) → low shininess
    float roughness = material.roughness_factor;
    float ao = 1.0;
    if (hasTexture(material, TEXTURE_METALLIC_ROUGHNESS_AO)) {
        vec3 orm = texture(textures[nonuniformEXT(material.metallic_roughness_ao_texture_index)], in_texture).rgb;
        roughness *= orm.g;
        // Ambient Occlusion: mix(1, ao_sample, strength) — only applied to ambient term
        ao = mix(1.0, orm.r, material.occlusion_strength_factor);
    }
    float shininess = pow(2.0, 10.0 * (1.0 - roughness) + 1.0);

    final_color += phong_directionals(fragment_world_normal, in_world_position, albedo, shininess, material.metallic_factor, ao);
    final_color += phong_points(fragment_world_normal, in_world_position, albedo, shininess, material.metallic_factor, ao);
    final_color += phong_spots(fragment_world_normal, in_world_position, albedo, shininess, material.metallic_factor, ao);

    // Emissive — texture (if any) multiplied by emissive_factor.
    // Default factor is [0,0,0] so nothing is emitted unless the material sets it.
    vec4 emissive = material.emissive_factor_color;
    if (hasTexture(material, TEXTURE_EMISSIVE)) {
        emissive *= texture(textures[nonuniformEXT(material.emissive_texture_index)], in_texture);
    }

    final_color += emissive;
    final_color.a = hasProperty(material.properties, MATERIAL_ALPHA_BLEND) ? albedo.a : 1.0;

    out_color = final_color;

}
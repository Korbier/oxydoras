#version 450

layout(location = 0) out vec3 out_world_position;
layout(location = 1) out vec2 out_texture;
layout(location = 2) out vec3 out_world_normal;
layout(location = 3) out mat3 out_tbn_matrix;
layout(location = 6) flat out uint out_material_index;

layout(location=0) in vec4 in_position;
layout(location=1) in vec4 in_normal;
layout(location=2) in vec4 in_texture;
layout(location=3) in vec4 in_tangent;
layout(location=4) in uvec4 in_joints;
layout(location=5) in vec4 in_weights;

layout(set = 1, binding = 0) uniform Globals {
    mat4 projection_perspective;
    mat4 projection_orthographic;
    mat4 view;
    vec4 camera_position;
} globals;

// Matrices de joints de tous les skins de la frame (voir JointUniform).
layout(set = 3, binding = 0) readonly buffer Joints {
    mat4 joint_matrices[];
};

struct DrawData {
    mat4 model_matrix;
    uint material_index;
    uint joint_offset;
    uint _padding0;
    uint _padding1;
};

layout(std430, set = 4, binding = 0) readonly buffer DrawDataTable {
    DrawData draws[];
} draw_data_table;

const uint NOT_SKINNED = 0xFFFFFFFFu;

void main() {
    DrawData draw_data = draw_data_table.draws[gl_InstanceIndex];

    vec4 position = vec4(in_position.xyz, 1.0);
    vec3 local_normal = in_normal.xyz;
    vec3 local_tangent = in_tangent.xyz;

    if (draw_data.joint_offset != NOT_SKINNED) {
        uint base = draw_data.joint_offset;
        mat4 skin_matrix =
            in_weights.x * joint_matrices[base + in_joints.x] +
            in_weights.y * joint_matrices[base + in_joints.y] +
            in_weights.z * joint_matrices[base + in_joints.z] +
            in_weights.w * joint_matrices[base + in_joints.w];
        position = skin_matrix * position;
        // mat3(skin_matrix) suffit pour les directions tant que les joints n'ont pas d'échelle non uniforme.
        local_normal = mat3(skin_matrix) * local_normal;
        local_tangent = mat3(skin_matrix) * local_tangent;
    }

    mat3 normal_matrix = mat3(transpose(inverse(draw_data.model_matrix)));

    gl_Position = globals.projection_perspective * globals.view * draw_data.model_matrix * position;

    out_world_position = (draw_data.model_matrix * position).xyz;
    out_world_normal = normal_matrix * local_normal;
    out_texture = in_texture.xy;
    out_material_index = draw_data.material_index;

    vec3 normal = normalize(normal_matrix * local_normal);

    vec3 raw_tangent = normal_matrix * local_tangent;
    vec3 tangent;
    if (length(raw_tangent) < 1e-6) {
        // Degenerate tangent: build an arbitrary perpendicular to normal
        vec3 up = abs(normal.y) < 0.999 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0);
        tangent = normalize(cross(normal, up));
    } else {
        // Gram-Schmidt re-orthogonalization
        vec3 t = normalize(raw_tangent);
        vec3 gs = t - dot(t, normal) * normal;
        tangent = length(gs) < 1e-6 ? normalize(cross(normal, t)) : normalize(gs);
    }

    float tangent_handedness = (in_tangent.w == 0.0) ? 1.0 : in_tangent.w;
    vec3 bitangent = cross(tangent, normal) * tangent_handedness;

    out_tbn_matrix = mat3(tangent, bitangent, normal);

}

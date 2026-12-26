#version 450

layout(location = 0) out vec2 out_texture;

layout(location=0) in vec4 in_position;
layout(location=1) in vec4 in_texture;

layout(set = 1, binding = 0) uniform Globals {
    mat4 projection_perspective;
    mat4 projection_orthographic;
    mat4 view;
    vec4 camera_position;
} globals;

layout(push_constant) uniform PushConstants {
    mat4 model_matrix;
    uint material_index;
} pushConstants;

void main() {
    gl_Position = globals.projection_perspective * globals.view * pushConstants.model_matrix * vec4(in_position.xyz, 1.0);
    out_texture = in_texture.xy;
}

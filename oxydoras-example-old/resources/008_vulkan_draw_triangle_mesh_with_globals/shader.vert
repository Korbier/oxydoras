#version 450

layout(location=0) in vec4 in_position;

layout(set = 0, binding = 0) uniform Globals {
    mat4 projection_perspective;
    mat4 projection_orthographic;
    mat4 view;
    vec4 camera_position;
} globals;

void main()
{
    gl_Position = globals.projection_perspective * globals.view * vec4(in_position.xyz, 1.0);
}

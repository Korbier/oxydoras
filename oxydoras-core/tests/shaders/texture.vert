#version 450

layout(location = 0) in vec2 position;
layout(location = 1) in vec2 uv;
layout(location = 2) in uint material;

layout(location = 0) out vec2 texture_position;
layout(location = 1) flat out uint material_index;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
    texture_position = uv;
    material_index = material;
}

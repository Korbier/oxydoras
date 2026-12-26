#version 450

layout(location = 0) in vec2 position;
layout(location = 1) in uint material;

layout(location = 0) flat out uint material_index;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
    material_index = material;
}

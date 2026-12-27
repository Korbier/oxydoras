#version 450

// Les lettres et les formes de base, ou une image du jeu.
layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 texture_position;
layout(location = 1) in vec4 tint;

layout(location = 0) out vec4 pixel;

void main() {
    pixel = tint * texture(source, texture_position);
}

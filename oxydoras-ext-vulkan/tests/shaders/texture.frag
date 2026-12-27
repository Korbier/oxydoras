#version 450

layout(set = 0, binding = 0) uniform Material {
    vec4 tint;
};

// Pas de binding 1 : les numéros d'un layout peuvent avoir des trous.
layout(set = 0, binding = 2) uniform sampler2D textures[2];

layout(location = 0) out vec4 pixel;

void main() {
    pixel = tint * texture(textures[1], vec2(0.5));
}

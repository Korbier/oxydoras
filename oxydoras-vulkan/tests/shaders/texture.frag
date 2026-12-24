#version 450

layout(set = 0, binding = 0) uniform Materiau {
    vec4 teinte;
};

// Pas de binding 1 : les numéros d'un layout peuvent avoir des trous.
layout(set = 0, binding = 2) uniform sampler2D textures[2];

layout(location = 0) out vec4 pixel;

void main() {
    pixel = teinte * texture(textures[1], vec2(0.5));
}

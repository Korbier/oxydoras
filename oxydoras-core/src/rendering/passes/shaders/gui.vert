#version 450

layout(push_constant) uniform Screen {
    // Des points de l'interface vers l'écran de Vulkan, de -1 à 1.
    vec2 scale;
    vec2 translation;
};

layout(location = 0) in vec2 position;
layout(location = 1) in vec2 uv;
layout(location = 2) in vec4 color;

layout(location = 0) out vec2 texture_position;
layout(location = 1) out vec4 tint;

// L'interface donne des couleurs sRGB, et la fenêtre attend des couleurs linéaires, qu'elle convertit elle-même. Sans cela, les panneaux
// seraient délavés.
vec3 linear_from_srgb(vec3 srgb) {
    return mix(srgb / 12.92, pow((srgb + 0.055) / 1.055, vec3(2.4)), greaterThan(srgb, vec3(0.04045)));
}

void main() {
    gl_Position = vec4(position * scale + translation, 0.0, 1.0);
    texture_position = uv;
    tint = vec4(linear_from_srgb(color.rgb), color.a);
}

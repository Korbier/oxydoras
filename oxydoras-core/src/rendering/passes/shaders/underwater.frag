#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(push_constant) uniform Settings {
    // En secondes.
    float time;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    // Deux vagues, de tailles et de vitesses différentes : une seule se répéterait trop.
    vec2 wave = vec2(sin(place.y * 14.0 + time * 1.6) + 0.5 * sin(place.y * 31.0 - time * 2.3), cos(place.x * 17.0 + time * 1.3) + 0.5 * cos(place.x * 37.0 + time * 1.9));
    vec2 seen = place + wave * 0.004;
    vec3 color = texture(source, seen).rgb;
    // L'eau arrête d'abord le rouge.
    color *= vec3(0.35, 0.8, 0.95);
    color += vec3(0.0, 0.025, 0.045);

    // Les reflets mouvants de la surface : là où deux hasards doux se croisent.
    vec2 position = place * vec2(textureSize(source, 0)) / float(textureSize(source, 0).y) * 7.0;
    float first = noise(position + time * vec2(0.35, 0.2));
    float second = noise(position * 1.4 - time * vec2(0.25, 0.3));
    float ripple = pow(1.0 - abs(first - second), 14.0);
    color *= 1.0 + 0.7 * ripple * (1.0 - 0.6 * place.y);
    pixel = vec4(color, 1.0);
}

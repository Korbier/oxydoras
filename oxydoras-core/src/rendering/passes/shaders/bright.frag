#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(push_constant) uniform Settings {
    // En dessous, rien ne brille.
    float threshold;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

// Ne garde que ce qui brille. Le début du bloom, des rayons de lumière et des reflets d'objectif.
void main() {
    // Un seul pixel énorme ferait clignoter tout le halo quand la caméra bouge.
    vec3 color = clamp(texture(source, place).rgb, 0.0, 40.0);
    float strongest = max(color.r, max(color.g, color.b));
    // Ce qui dépasse, en gardant la teinte.
    pixel = vec4(color * max(strongest - threshold, 0.0) / max(strongest, 0.0001), 1.0);
}

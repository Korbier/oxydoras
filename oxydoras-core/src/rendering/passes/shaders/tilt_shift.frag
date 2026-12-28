#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int SAMPLES = 40;

void main() {
    // Net sur une bande horizontale, puis de plus en plus flou : c'est ainsi que l'œil voit une maquette de près.
    float blur = smoothstep(0.1, 0.45, abs(place.y - 0.55));
    vec2 size = vec2(textureSize(source, 0));
    vec2 radius = blur * 0.016 * vec2(size.y / size.x, 1.0);
    vec3 sum = vec3(0.0);
    for (int i = 0; i < SAMPLES; i++) {
        sum += texture(source, place + spiral(i, SAMPLES, 0.0) * radius).rgb;
    }
    vec3 color = sum / float(SAMPLES);
    // Des couleurs de jouet peint.
    pixel = vec4(max(mix(vec3(brightness(color)), color, 1.45), 0.0), 1.0);
}

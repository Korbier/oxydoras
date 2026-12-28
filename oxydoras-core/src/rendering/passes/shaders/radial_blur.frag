#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int SAMPLES = 24;

void main() {
    // L'image fonce vers nous : nette au centre, étirée vers les bords.
    vec2 from_center = place - 0.5;
    float strength = smoothstep(0.08, 0.7, length(from_center)) * 0.22;
    float shift = random(gl_FragCoord.xy);
    vec3 sum = vec3(0.0);
    for (int i = 0; i < SAMPLES; i++) {
        sum += texture(source, place - from_center * strength * (float(i) + shift) / float(SAMPLES)).rgb;
    }
    pixel = vec4(sum / float(SAMPLES), 1.0);
}

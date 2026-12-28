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
    vec2 size = vec2(textureSize(source, 0));
    float line = floor(place.y * 240.0);
    float tick = mod(floor(time * 30.0), 1024.0);

    // Chaque ligne tremble un peu, et une bande abîmée remonte l'écran.
    vec2 seen = place;
    seen.x += (random(vec2(line, tick)) - 0.5) * 0.0015 + sin(place.y * 9.0 + time * 1.3) * 0.0008;
    float band = fract(place.y + time * 0.12);
    float damage = smoothstep(0.0, 0.03, band) * smoothstep(0.09, 0.05, band);
    seen.x += damage * (random(vec2(line, tick + 7.0)) - 0.5) * 0.03;

    // La bande garde la lumière assez nette, mais étale les couleurs vers la droite.
    vec3 sharp = to_eye(texture(source, seen).rgb);
    vec3 smeared = vec3(0.0);
    for (int i = 0; i < 8; i++) {
        smeared += to_eye(texture(source, seen - vec2(float(i) * 0.0018 - 0.002, 0.0)).rgb) / 8.0;
    }
    vec3 color = brightness(sharp) + (smeared - brightness(smeared)) * 1.2;

    // Du bruit, des lignes, des noirs délavés.
    color += (random(vec2(floor(place.x * 320.0), line) + tick) - 0.5) * (0.06 + 0.35 * damage);
    color *= 0.95 + 0.05 * cos(place.y * 240.0 * 2.0 * PI);
    color = 0.05 + color * vec3(0.93, 0.9, 0.96);

    // En bas, là où les têtes de lecture se relaient, l'image se tord.
    float bottom = smoothstep(0.975, 0.985, place.y);
    color = mix(color, vec3(random(vec2(floor(place.x * 90.0), line + tick))) * 0.8, bottom * 0.7);
    pixel = vec4(from_eye(clamp(color, 0.0, 1.0)), 1.0);
}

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
    // Un nouveau tirage 12 fois par seconde. Par moments seulement : une panne permanente ne surprend plus.
    float tick = mod(floor(time * 12.0), 1024.0);
    float crisis = step(0.45, random(vec2(floor(tick / 6.0), 3.0)));
    float strength = mix(0.15, 1.0, crisis);

    // Des bandes de plusieurs hauteurs glissent sur le côté.
    vec2 seen = place;
    for (int i = 0; i < 3; i++) {
        float count = 7.0 + 17.0 * float(i);
        vec2 band = vec2(floor(place.y * count), tick + 31.0 * float(i));
        float moved = step(0.86, random(band));
        seen.x += moved * (random(band + 5.3) - 0.5) * 0.16 * strength;
    }
    seen.x = fract(seen.x);

    // Des blocs lisent ailleurs, comme une vidéo mal reçue.
    vec2 block = floor(place * vec2(16.0, 9.0));
    if (random(block + tick * 1.7) > 1.0 - 0.05 * strength) {
        seen = fract(seen + random2(block + tick) * 0.3);
    }

    // Le rouge et le bleu se décollent.
    float shift = (0.003 + 0.012 * random(vec2(tick, 9.0)) * crisis) * strength;
    vec3 color = vec3(texture(source, seen + vec2(shift, 0.0)).r, texture(source, seen).g, texture(source, seen - vec2(shift, 0.0)).b);
    pixel = vec4(color, 1.0);
}

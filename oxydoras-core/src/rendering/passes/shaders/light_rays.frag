#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(push_constant) uniform Settings {
    // La place du soleil dans l'image. Il peut être en dehors.
    vec2 sun;
    // 0 : pas de soleil devant la caméra.
    float strength;
};

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const int STEPS = 48;

/// Seulement ce qui brille autour du soleil : une lampe, ailleurs dans l'image, ferait elle aussi des traits, dans le mauvais sens.
float near_sun(vec2 seen) {
    vec2 size = vec2(textureSize(source, 0));
    return smoothstep(0.35, 0.05, length((seen - sun) * vec2(size.x / size.y, 1.0)));
}

// Chaque pixel regarde en direction du soleil et additionne la lumière qu'il y trouve. Un objet sur le chemin en cache une partie : c'est ce qui
// dessine les rayons.
void main() {
    // Chaque pixel part d'un peu plus loin ou d'un peu plus près : sans cela, les 48 lectures feraient des cercles visibles.
    vec2 step = (sun - place) * 0.9 / float(STEPS);
    vec2 seen = place + step * random(gl_FragCoord.xy);
    vec3 sum = vec3(0.0);
    float weight = 1.0;
    for (int i = 0; i < STEPS; i++) {
        // Hors de l'image, on ne sait pas ce qu'il y a.
        if (seen == clamp(seen, 0.0, 1.0)) {
            sum += min(texture(source, seen).rgb, 4.0) * near_sun(seen) * weight;
        }
        seen += step;
        weight *= 0.97;
    }
    pixel = vec4(sum * strength / float(STEPS), 1.0);
}

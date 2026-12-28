#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec3 color = to_eye(texture(source, place).rgb);
    // Plus de contraste.
    color = mix(color, smoothstep(0.0, 1.0, color), 0.5);
    // Du bleu-vert dans l'ombre et de l'orange dans la lumière : les visages se détachent du décor.
    float light = brightness(color);
    color += mix(vec3(-0.05, 0.015, 0.06), vec3(0.07, 0.015, -0.07), smoothstep(0.15, 0.75, light));
    // Les bandes noires d'une image en 2,39 sur 1, si la fenêtre est moins large que cela.
    vec2 size = vec2(textureSize(source, 0));
    float half_height = 0.5 * min(size.x / size.y / 2.39, 1.0);
    pixel = vec4(from_eye(color) * step(abs(place.y - 0.5), half_height), 1.0);
}

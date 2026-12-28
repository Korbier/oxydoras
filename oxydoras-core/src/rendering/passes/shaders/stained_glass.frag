#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 aspect = vec2(size.x / size.y, 1.0);
    // Une case sur 28 de haut, avec un point au hasard dans chacune. Chaque morceau de verre est fait de ce qui est plus près de son point que des
    // autres : un diagramme de Voronoï.
    vec2 position = place * aspect * 28.0;
    vec2 cell = floor(position);
    vec2 center = vec2(0.0);
    float nearest = 100.0;
    for (int i = 0; i < 25; i++) {
        vec2 neighbor = cell + vec2(i % 5 - 2, i / 5 - 2);
        vec2 point = neighbor + random2(neighbor);
        float distance = distance(position, point);
        if (distance < nearest) {
            nearest = distance;
            center = point;
        }
    }
    // La distance au joint : la ligne à égale distance de deux points.
    float border = 100.0;
    for (int i = 0; i < 25; i++) {
        vec2 neighbor = cell + vec2(i % 5 - 2, i / 5 - 2);
        vec2 point = neighbor + random2(neighbor);
        if (distance(point, center) > 0.001) {
            border = min(border, dot(0.5 * (point + center) - position, normalize(point - center)));
        }
    }
    vec3 color = to_eye(texture(source, center / 28.0 / aspect).rgb);
    color = clamp(mix(vec3(brightness(color)), color, 1.6) * 1.15, 0.0, 1.0);
    // Le verre n'est jamais tout à fait uni.
    color *= 0.9 + 0.2 * noise(position * 1.5);
    pixel = vec4(from_eye(mix(vec3(0.05), color, smoothstep(0.04, 0.09, border))), 1.0);
}

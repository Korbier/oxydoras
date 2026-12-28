#version 450
#extension GL_GOOGLE_include_directive : require

#define LIGHTING_BINDING 1
#include "lighting.glsl"

// Une surface par colonne, donnée par le test. Même contenu que `Surface`, mais avec la disposition d'un buffer.
struct Point {
    vec3 position;
    float metallic;
    vec3 normal;
    float roughness;
    vec3 base_color;
    float occlusion;
};

layout(std430, set = 0, binding = 0) readonly buffer Points {
    Point points[];
};

layout(location = 0) out vec4 pixel;

void main() {
    Point point = points[int(gl_FragCoord.x)];
    pixel = vec4(reflected_light(Surface(point.position, point.normal, point.base_color, point.metallic, point.roughness, point.occlusion, vec3(0.0), 1.0)), 1.0);
}

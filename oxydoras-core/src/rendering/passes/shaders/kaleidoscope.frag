#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    vec2 size = vec2(textureSize(source, 0));
    vec2 aspect = vec2(size.x / size.y, 1.0);
    vec2 from_center = (place - 0.5) * aspect;
    // Six parts de gâteau, chacune pliée en deux comme dans un miroir. La part montrée part du centre vers la droite, un peu en haut.
    float slice = PI / 3.0;
    float angle = atan(from_center.y, from_center.x);
    angle = abs(mod(angle + slice * 0.5, slice) - slice * 0.5) - 0.6;
    vec2 seen = length(from_center) * vec2(cos(angle), sin(angle)) / aspect + 0.5;
    // Hors de l'image, elle se reflète encore, au lieu d'étirer son bord.
    seen = 1.0 - abs(1.0 - mod(seen, 2.0));
    pixel = vec4(texture(source, seen).rgb, 1.0);
}

#version 450
#extension GL_GOOGLE_include_directive : require

#include "common.glsl"

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

vec3 color_at(vec2 seen) {
    return texture(source, seen).rgb;
}

/// Les escaliers se voient avec l'œil : c'est donc sa lumière à lui qu'on compare.
float light_at(vec2 seen) {
    return brightness(to_eye(color_at(seen)));
}

// FXAA, d'après Timothy Lottes : trouver les bords en escalier, et les flouter dans leur longueur seulement.
void main() {
    vec2 step = 1.0 / vec2(textureSize(source, 0));
    float here = light_at(place);
    float top_left = light_at(place + vec2(-0.5, -0.5) * step), top_right = light_at(place + vec2(0.5, -0.5) * step);
    float bottom_left = light_at(place + vec2(-0.5, 0.5) * step), bottom_right = light_at(place + vec2(0.5, 0.5) * step);
    float darkest = min(here, min(min(top_left, top_right), min(bottom_left, bottom_right)));
    float lightest = max(here, max(max(top_left, top_right), max(bottom_left, bottom_right)));

    // Pas de bord ici : l'image reste nette.
    if (lightest - darkest < max(0.04, lightest * 0.1)) {
        pixel = vec4(color_at(place), 1.0);
        return;
    }

    // Le long du bord : à angle droit de la direction où la lumière change.
    vec2 along = vec2(bottom_left + bottom_right - top_left - top_right, top_left + bottom_left - top_right - bottom_right);
    float gentle = max((top_left + top_right + bottom_left + bottom_right) * 0.03, 0.008);
    along = clamp(along / (min(abs(along.x), abs(along.y)) + gentle), -8.0, 8.0) * step;

    // Deux lectures proches, puis quatre plus étalées. Si les plus lointaines sortent du bord, les proches suffisent.
    vec3 close = 0.5 * (color_at(place - along / 6.0) + color_at(place + along / 6.0));
    vec3 wide = close * 0.5 + 0.25 * (color_at(place - along * 0.5) + color_at(place + along * 0.5));
    float light = brightness(to_eye(wide));
    pixel = vec4(light < darkest || light > lightest ? close : wide, 1.0);
}

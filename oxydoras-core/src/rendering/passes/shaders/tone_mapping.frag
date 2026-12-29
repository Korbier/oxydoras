#version 450

// Ramène une image HDR entre 0 et 1. Les couleurs lues et écrites sont linéaires : la fenêtre fait elle-même la conversion en sRGB.
layout(set = 0, binding = 0) uniform sampler2D source;

layout(push_constant) uniform ToneMapping {
    float light_factor;
    // Les numéros de `ToneCurve`.
    uint curve;
};

const uint REINHARD = 0;
const uint ACES = 1;

layout(location = 0) out vec4 pixel;

vec3 reinhard(vec3 color) {
    return color / (1.0 + color);
}

// L'approximation de Krzysztof Narkowicz : la vraie courbe ACES demande bien plus de calculs.
vec3 aces(vec3 color) {
    return color * (2.51 * color + 0.03) / (color * (2.43 * color + 0.59) + 0.14);
}

// « PBR Neutral », du groupe Khronos : https://github.com/KhronosGroup/ToneMapping
// Cette fonction vient de leur code, sous licence Apache 2.0 (`oxydoras-core/licenses/Apache-2.0.txt`). Modifiée : noms et commentaires.
vec3 neutral(vec3 color) {
    // En dessous, la couleur ne change plus.
    const float compression_start = 0.8 - 0.04;

    // Retire le voile blanc que les reflets ajoutent à tous les matériaux.
    float darkest = min(color.r, min(color.g, color.b));
    color -= darkest < 0.08 ? darkest - 6.25 * darkest * darkest : 0.04;

    float peak = max(color.r, max(color.g, color.b));
    if (peak < compression_start) {
        return color;
    }

    // Les trois composantes sont réduites ensemble : la teinte reste la même.
    const float room = 1.0 - compression_start;
    float new_peak = 1.0 - room * room / (peak + room - compression_start);
    color *= new_peak / peak;

    // Une lumière très forte tire vers le blanc.
    float whiteness = 1.0 - 1.0 / (0.15 * (peak - new_peak) + 1.0);
    return mix(color, vec3(new_peak), whiteness);
}

void main() {
    // Le pixel exact, sans mélange avec ses voisins : une lumière énorme déborderait sur eux.
    vec3 light = texelFetch(source, ivec2(gl_FragCoord.xy), 0).rgb;
    // Le maximum d'une image HDR : au-delà, une couleur devient infinie, et la courbe donnerait un pixel noir.
    vec3 color = clamp(light, 0.0, 65504.0) * light_factor;
    if (curve == REINHARD) {
        color = reinhard(color);
    } else if (curve == ACES) {
        color = aces(color);
    } else {
        color = neutral(color);
    }
    pixel = vec4(color, 1.0);
}

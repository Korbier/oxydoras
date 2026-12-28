#version 450

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

const float PI = 3.14159265;

void main() {
    vec2 size = vec2(textureSize(source, 0));

    // Le verre est bombé : plus on s'éloigne du milieu d'un bord, plus on lit loin du centre. (0, 0) est le centre de l'écran.
    vec2 from_center = place * 2.0 - 1.0;
    from_center *= 1.0 + vec2(0.03, 0.05) * from_center.yx * from_center.yx;
    vec2 seen = from_center * 0.5 + 0.5;

    // Le rouge et le bleu visent un peu à côté du vert, de plus en plus vers les bords.
    vec2 shift = from_center * 0.0015;
    vec3 color = vec3(texture(source, seen + shift).r, texture(source, seen).g, texture(source, seen - shift).b);

    // Environ 180 lignes, claires au milieu et sombres entre deux. Un nombre entier de pixels chacune, comme les blocs de `pixel_art.frag`.
    float line_height = max(floor(size.y / 180.0 + 0.5), 1.0);
    float line = 0.5 - 0.5 * cos(2.0 * PI * seen.y * size.y / line_height);
    // Une couleur vive déborde sur l'espace sombre. Le tout est éclairci, pour rendre la lumière que les lignes enlèvent.
    float gap = mix(0.45, 0.75, max(color.r, max(color.g, color.b)));
    color *= mix(gap, 1.0, line) * 1.25;

    // Des bords plus sombres, puis du noir hors du verre, avec un dégradé d'un pixel.
    vec2 to_edge = 1.0 - abs(from_center);
    color *= mix(0.5, 1.0, smoothstep(0.0, 0.35, to_edge.x) * smoothstep(0.0, 0.35, to_edge.y));
    vec2 inside = clamp(to_edge * size * 0.5, 0.0, 1.0);
    pixel = vec4(color * inside.x * inside.y, 1.0);
}

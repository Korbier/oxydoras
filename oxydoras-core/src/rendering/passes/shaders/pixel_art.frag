#version 450

layout(set = 0, binding = 0) uniform sampler2D source;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

/// Le nombre de valeurs possibles pour le rouge, pour le vert et pour le bleu : 512 couleurs en tout, comme la Mega Drive.
const float LEVELS = 8.0;

/// La trame : dans chaque carré de 4 blocs sur 4, l'ordre dans lequel les blocs passent à la valeur du dessus.
const float ORDER[16] = float[](0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0);

void main() {
    // Environ 180 blocs de haut, quelle que soit la fenêtre. Un nombre entier de pixels, pour qu'ils aient tous la même taille.
    vec2 size = vec2(textureSize(source, 0));
    float block_size = max(floor(size.y / 180.0 + 0.5), 1.0);
    vec2 block = floor(place * size / block_size);

    // La moyenne de quatre points du bloc : avec un seul, les petits détails clignotent quand la caméra bouge.
    vec3 color = vec3(0.0);
    for (int i = 0; i < 4; i++) {
        vec2 inside = vec2(i % 2, i / 2) * 0.5 + 0.25;
        color += texture(source, (block + inside) * block_size / size).rgb * 0.25;
    }

    // Des valeurs régulières pour l'œil, qui distingue mieux les couleurs sombres : `pow` y passe, puis en revient.
    color = pow(clamp(color, 0.0, 1.0), vec3(1.0 / 2.2));
    ivec2 cell = ivec2(block) % 4;
    // Plus la couleur est proche de la valeur du dessus, plus il y a de blocs qui y passent : de loin, l'œil voit la bonne couleur.
    float threshold = (ORDER[cell.y * 4 + cell.x] + 0.5) / 16.0;
    color = floor(color * (LEVELS - 1.0) + threshold) / (LEVELS - 1.0);
    pixel = vec4(pow(color, vec3(2.2)), 1.0);
}

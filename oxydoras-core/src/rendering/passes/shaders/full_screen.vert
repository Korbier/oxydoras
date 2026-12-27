#version 450

// (0, 0) en haut à gauche de l'image, (1, 1) en bas à droite.
layout(location = 0) out vec2 place;

void main() {
    // Un seul triangle, deux fois plus grand que l'écran : ce qui dépasse n'est pas dessiné. Il n'a pas besoin de vertex buffer.
    vec2 corners[3] = vec2[](vec2(0.0, 0.0), vec2(0.0, 2.0), vec2(2.0, 0.0));
    place = corners[gl_VertexIndex];
    gl_Position = vec4(place * 2.0 - 1.0, 0.0, 1.0);
}

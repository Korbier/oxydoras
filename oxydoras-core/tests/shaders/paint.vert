#version 450

layout(push_constant) uniform Paint {
    vec4 color;
    vec2 size;
    float depth;
};

void main() {
    // Un rectangle en deux triangles, à partir d'en haut à gauche. `size` va de 0 à 1.
    vec2 corners[6] = vec2[](vec2(0, 0), vec2(0, 1), vec2(1, 1), vec2(1, 1), vec2(1, 0), vec2(0, 0));
    gl_Position = vec4(corners[gl_VertexIndex] * size * 2.0 - 1.0, depth, 1.0);
}

#version 450

layout(location = 0) in vec3 position;

layout(location = 0) out vec3 interpolated_color;

// Une couleur par sommet : en haut, à gauche, à droite.
const vec3 COLORS[3] = vec3[](vec3(1.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), vec3(0.0, 0.0, 1.0));

void main() {
    // Dans un mesh, y monte. Dans Vulkan, y vaut -1 en haut de l'écran et 1 en bas.
    gl_Position = vec4(position.x, -position.y, 0.0, 1.0);
    interpolated_color = COLORS[gl_VertexIndex];
}

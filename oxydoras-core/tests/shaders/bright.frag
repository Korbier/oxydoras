#version 450

// Une couleur par colonne, dont la plupart dépassent 1.
const vec3 COLORS[6] = vec3[](vec3(0.5), vec3(1.0), vec3(5.0), vec3(2.0, 0.5, 0.05), vec3(1e30), vec3(0.0));

layout(location = 0) out vec4 pixel;

void main() {
    pixel = vec4(COLORS[int(gl_FragCoord.x)], 1.0);
}

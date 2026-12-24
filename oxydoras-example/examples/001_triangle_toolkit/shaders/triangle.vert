#version 450

layout(location = 0) in vec2 position;
layout(location = 1) in vec3 couleur;

layout(location = 0) out vec3 couleur_interpolee;

void main() {
    gl_Position = vec4(position, 0.0, 1.0);
    couleur_interpolee = couleur;
}

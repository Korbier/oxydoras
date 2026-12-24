#version 450

layout(location = 0) in vec3 couleur_interpolee;

layout(location = 0) out vec4 pixel;

void main() {
    pixel = vec4(couleur_interpolee, 1.0);
}

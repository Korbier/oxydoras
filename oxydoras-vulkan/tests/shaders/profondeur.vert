#version 450

layout(location = 0) in vec2 position;

layout(push_constant) uniform Parametres {
    vec3 couleur;
    float profondeur; // de 0, tout près, à 1, au loin
};

layout(location = 0) out vec3 couleur_interpolee;

void main() {
    gl_Position = vec4(position, profondeur, 1.0);
    couleur_interpolee = couleur;
}

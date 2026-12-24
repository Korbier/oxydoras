#version 450

layout(location = 0) in vec2 position;

layout(push_constant) uniform Parametres {
    vec3 couleur;
};

layout(location = 0) out vec3 couleur_interpolee;

void main() {
    // Instance 0 à gauche, instance 1 à droite.
    gl_Position = vec4(position.x + float(gl_InstanceIndex) - 0.5, position.y, 0.0, 1.0);
    couleur_interpolee = couleur;
}

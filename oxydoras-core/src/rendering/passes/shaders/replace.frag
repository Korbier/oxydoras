#version 450

// La première image ne sert pas ici : le graphe la recopie quand l'effet est coupé. Sans elle, il recopierait la seconde, déjà transformée.
layout(set = 0, binding = 0) uniform sampler2D source;
layout(set = 0, binding = 1) uniform sampler2D replacement;

layout(location = 0) in vec2 place;

layout(location = 0) out vec4 pixel;

void main() {
    pixel = texture(replacement, place);
}

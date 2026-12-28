// Retrouver la distance et la place d'un pixel à partir de la profondeur. Les réglages viennent de `lens_settings`, dans `effects/light.rs`.

/// `lens` : la largeur et la hauteur vues à un mètre, divisées par deux, puis la distance la plus proche et la plus lointaine.
float distance_from_depth(float depth, vec4 lens) {
    // La profondeur du moteur est inversée : 1 tout près, 0 au plus loin.
    return lens.z * lens.w / (lens.z + depth * (lens.w - lens.z));
}

/// La place du pixel par rapport à la caméra, en mètres : X vers la droite, Y vers le bas, Z vers l'avant.
vec3 position_from_depth(vec2 place, float depth, vec4 lens) {
    float ahead = distance_from_depth(depth, lens);
    return vec3((place * 2.0 - 1.0) * lens.xy * ahead, ahead);
}

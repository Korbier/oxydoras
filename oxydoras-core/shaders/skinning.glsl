// La peau des personnages, à inclure dans un vertex shader.
//
//     #extension GL_GOOGLE_include_directive : require
//     #define JOINT_MATRICES_BINDING 4
//     #define VERTEX_JOINTS_BINDING 5
//     #include "skinning.glsl"
//
// Le premier buffer contient `SceneView::joint_matrices`, envoyé à chaque frame. Le second vient de `GpuMeshes::vertex_joints`. Ils sont dans le set
// 0 ; pour un autre, définir aussi SKINNING_SET.
//
// Chaque objet donne au shader le `Skin` calculé par `GpuMeshes::skin`. Un objet sans squelette passe par le même shader, et dans le même dessin.
//
// Après une modification ici, recompiler tous les shaders qui incluent ce fichier.

#ifndef SKINNING_GLSL
#define SKINNING_GLSL

#ifndef SKINNING_SET
#define SKINNING_SET 0
#endif

// Même disposition que `Skin`, dans `gpu_meshes.rs`.
struct Skin {
    uint first_joint;
    uint vertex_to_joints;
};

const uint NOT_SKINNED = 0xFFFFFFFFu;

// Même disposition que `VertexJoints`, dans `mesh/joints.rs`. GLSL n'a pas de nombres de 16 bits sans extension : ils sont rangés par deux.
struct VertexJoints {
    uvec2 joints;
    uvec2 weights;
};

// Les os de tous les personnages, bout à bout. Chaque matrice emmène un sommet de son mesh vers le monde, comme si seul cet os le tenait.
layout(std430, set = SKINNING_SET, binding = JOINT_MATRICES_BINDING) readonly buffer JointMatrices {
    mat4 joint_matrices[];
};

// Les os et les poids de chaque sommet, pour les seuls meshes qui ont un squelette.
layout(std430, set = SKINNING_SET, binding = VERTEX_JOINTS_BINDING) readonly buffer AllVertexJoints {
    VertexJoints vertex_joints[];
};

// Du mesh vers le monde, pour ce sommet. `world_from_object` est rendue telle quelle si l'objet n'a pas de squelette.
//
// Un sommet près du coude suit à moitié le bras et à moitié l'avant-bras : sa matrice est la moyenne des deux.
mat4 world_from_vertex(Skin skin, mat4 world_from_object) {
    if (skin.first_joint == NOT_SKINNED) {
        return world_from_object;
    }
    // `gl_VertexIndex` compte dans le buffer partagé des sommets. L'addition peut dépasser le plus grand `uint` et repartir de 0 : c'est voulu.
    VertexJoints vertex = vertex_joints[uint(gl_VertexIndex) + skin.vertex_to_joints];
    uvec4 joints = skin.first_joint + uvec4(vertex.joints.x & 0xFFFFu, vertex.joints.x >> 16, vertex.joints.y & 0xFFFFu, vertex.joints.y >> 16);
    // De 0 à 65535 dans le buffer, de 0 à 1 ici.
    vec4 weights = vec4(unpackUnorm2x16(vertex.weights.x), unpackUnorm2x16(vertex.weights.y));
    return joint_matrices[joints.x] * weights.x + joint_matrices[joints.y] * weights.y + joint_matrices[joints.z] * weights.z + joint_matrices[joints.w] * weights.w;
}

#endif

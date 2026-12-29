use bytemuck::{Pod, Zeroable};

/// Les os que suit un sommet, quatre au plus, et le poids de chacun. Dans [`Mesh::joints`](crate::rendering::mesh::Mesh::joints).
///
/// Au milieu de l'avant-bras, un sommet ne suit que lui. Près du coude, il suit à moitié le bras : la peau se plie sans se casser.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
pub struct VertexJoints {
    /// Des places dans le [`Skeleton`](crate::scene::Skeleton).
    joints: [u16; 4],
    /// 65 535 veut dire 1. Leur somme vaut toujours 65 535 : avec moins, le sommet serait tiré vers l'origine du monde.
    weights: [u16; 4],
}

impl VertexJoints {
    /// Les poids sont ramenés à une somme de 1. Un poids négatif ou infini est compté comme nul. Si tous le sont, le sommet suit le premier os.
    pub fn new(joints: [u16; 4], weights: [f32; 4]) -> Self {
        let weights = weights.map(|weight| if weight.is_finite() { weight.max(0.0) } else { 0.0 });
        // Divisés d'abord par le plus grand : la somme de quatre nombres immenses serait infinie.
        let largest = (1..4).fold(0, |largest, index| if weights[index] > weights[largest] { index } else { largest });
        if weights[largest] <= 0.0 {
            return Self::rigid(joints[0]);
        }
        let shares = weights.map(|weight| weight / weights[largest]);
        let sum: f32 = shares.iter().sum();
        let mut weights = shares.map(|share| (share / sum * 65_535.0).round() as u16);
        // Les arrondis peuvent ajouter ou enlever une ou deux unités : le plus grand poids les prend, où cela se voit le moins.
        let others: u32 = (0..4).filter(|index| *index != largest).map(|index| u32::from(weights[index])).sum();
        weights[largest] = (65_535 - others) as u16;
        // Un os sans poids peut avoir n'importe quel numéro dans un fichier. Le shader lit quand même sa matrice : il doit exister.
        let joints = std::array::from_fn(|index| if weights[index] == 0 { joints[largest] } else { joints[index] });
        Self { joints, weights }
    }

    /// Un sommet qui ne suit qu'un seul os.
    pub fn rigid(joint: u16) -> Self {
        Self { joints: [joint; 4], weights: [65_535, 0, 0, 0] }
    }

    pub fn joints(&self) -> [u16; 4] {
        self.joints
    }

    /// De 0 à 1.
    pub fn weights(&self) -> [f32; 4] {
        self.weights.map(|weight| f32::from(weight) / 65_535.0)
    }
}

//! La réverbération : le son d'une pièce.

use crate::synth::Frame;

/// Le nombre de parois simulées.
const LINES: usize = 8;

/// La distance de chaque paroi, en secondes. Des durées sans rapport simple entre elles : sinon, les échos tomberaient ensemble et la pièce
/// sonnerait comme un tuyau.
const LENGTHS: [f32; LINES] = [0.0297, 0.0371, 0.0411, 0.0437, 0.0533, 0.0617, 0.0689, 0.0773];

/// Les mélangeurs de l'entrée, en secondes.
const DIFFUSERS: [f32; 4] = [0.0043, 0.0061, 0.0089, 0.0127];

/// Une réverbération : le son rebondit entre huit parois, et chaque rebond repart vers toutes les autres. Très vite, on ne distingue plus les échos.
///
/// Cette construction s'appelle *feedback delay network*.
pub struct Reverb {
    /// Un mélangeur par oreille, sinon les deux entendraient la même pièce.
    diffusers: [[Diffuser; 4]; 2],
    lines: [Line; LINES],
    /// Ce que le filtre de l'entrée retient. Les graves d'une réverbération brouillent tout le morceau : on les retire.
    rumble: Frame,
    rumble_step: f32,
    size: f32,
    /// Depuis combien d'échantillons rien ne s'entend.
    quiet: usize,
    longest: usize,
    sample_rate: f32,
}

/// Un anneau de mémoire, qui rend le son après un temps fixe.
struct Ring {
    memory: Vec<f32>,
    position: usize,
}

struct Line {
    ring: Ring,
    /// Ce qui reste du son après un aller-retour.
    gain: f32,
    /// Les murs absorbent surtout les aigus : la fin d'une réverbération est plus sourde que son début.
    absorbed: f32,
}

/// Étale un son bref sans changer ses fréquences. Son nom usuel est *all-pass*.
struct Diffuser(Ring);

impl Ring {
    fn new(seconds: f32, sample_rate: f32) -> Self {
        Self { memory: vec![0.0; (seconds * sample_rate) as usize + 1], position: 0 }
    }

    fn read(&self) -> f32 {
        self.memory[self.position]
    }

    fn write(&mut self, sample: f32) {
        self.memory[self.position] = sample;
        self.position = (self.position + 1) % self.memory.len();
    }
}

impl Diffuser {
    fn process(&mut self, input: f32) -> f32 {
        const GAIN: f32 = 0.6;
        let old = self.0.read();
        let kept = input + old * GAIN;
        self.0.write(kept);
        old - kept * GAIN
    }
}

impl Reverb {
    pub fn new(sample_rate: u32) -> Self {
        let sample_rate = sample_rate as f32;
        let diffusers = |stretch: f32| DIFFUSERS.map(|seconds| Diffuser(Ring::new(seconds * stretch, sample_rate)));
        let mut reverb = Self {
            diffusers: [diffusers(1.0), diffusers(1.13)],
            lines: LENGTHS.map(|seconds| Line { ring: Ring::new(seconds, sample_rate), gain: 0.0, absorbed: 0.0 }),
            rumble: Frame::default(),
            rumble_step: 1.0 - (-std::f32::consts::TAU * 150.0 / sample_rate).exp(),
            size: 0.0,
            quiet: usize::MAX,
            longest: (0.1 * sample_rate) as usize,
            sample_rate,
        };
        reverb.set_size(2.0);
        reverb
    }

    /// À peu près le temps que le son met à s'éteindre, en secondes.
    pub fn set_size(&mut self, size: f32) {
        if size == self.size {
            return;
        }
        self.size = size;
        for line in &mut self.lines {
            // Après `size` secondes, il reste un millième du son : c'est la définition usuelle.
            let seconds = line.ring.memory.len() as f32 / self.sample_rate;
            line.gain = 0.001f32.powf(seconds / size);
        }
    }

    pub fn is_silent(&self) -> bool {
        self.quiet >= self.longest
    }

    /// Rend la réverbération seule, sans le son d'origine.
    pub fn process(&mut self, input: Frame) -> Frame {
        const ABSORPTION: f32 = 0.35;
        const LEVEL: f32 = 0.45;

        if self.is_silent() && input == Frame::default() {
            return Frame::default();
        }

        self.rumble += (input + self.rumble * -1.0) * self.rumble_step;
        let clear = input + self.rumble * -1.0;
        let [left_diffusers, right_diffusers] = &mut self.diffusers;
        let left = left_diffusers.iter_mut().fold(clear.left, |sample, diffuser| diffuser.process(sample));
        let right = right_diffusers.iter_mut().fold(clear.right, |sample, diffuser| diffuser.process(sample));

        let mut bounces = [0.0; LINES];
        for (bounce, line) in bounces.iter_mut().zip(&mut self.lines) {
            line.absorbed = line.ring.read() * (1.0 - ABSORPTION) + line.absorbed * ABSORPTION;
            *bounce = line.absorbed * line.gain;
        }

        // Une paroi sur deux pour chaque oreille, avec des signes différents : elles n'entendent jamais la même chose.
        let output = Frame {
            left: bounces[0] - bounces[2] + bounces[4] - bounces[6],
            right: bounces[1] - bounces[3] + bounces[5] - bounces[7],
        } * LEVEL;

        mix(&mut bounces);
        for (index, (line, bounce)) in self.lines.iter_mut().zip(bounces).enumerate() {
            line.ring.write(bounce + if index % 2 == 0 { left } else { right });
        }

        let silent = input == Frame::default() && bounces.iter().all(|bounce| bounce.abs() < 1e-5);
        self.quiet = if silent { self.quiet.saturating_add(1) } else { 0 };
        output
    }
}

/// Renvoie chaque rebond vers toutes les parois, sans ajouter ni perdre de puissance. C'est une matrice de Hadamard, calculée avec des additions.
fn mix(values: &mut [f32; LINES]) {
    for half in [1, 2, 4] {
        for index in (0..LINES).filter(|index| index & half == 0) {
            let (a, b) = (values[index], values[index + half]);
            values[index] = a + b;
            values[index + half] = a - b;
        }
    }
    // La racine de 8 : chacune des trois étapes double la puissance.
    values.iter_mut().for_each(|value| *value *= std::f32::consts::FRAC_1_SQRT_2 / 2.0);
}

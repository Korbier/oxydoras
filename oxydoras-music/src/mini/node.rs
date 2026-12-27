//! La mini-notation une fois lue, et sa transformation en motif.

use crate::fraction::Fraction;
use crate::mini::Atom;
use crate::pattern::{Pattern, euclid};

/// Un morceau de la mini-notation.
#[derive(Debug, Clone)]
pub(super) enum Node {
    Rest,
    Atom(Atom),
    /// `a b`
    Sequence(Vec<Step>),
    /// `<a b>`
    Alternate(Vec<Step>),
    /// `a, b`
    Stack(Vec<Node>),
    /// `a | b`
    Choice(Vec<Node>),
    /// `a*2`
    Fast(Box<Node>, Box<Node>),
    /// `a/2`
    Slow(Box<Node>, Box<Node>),
    /// `a(3,8,2)`
    Euclid {
        node: Box<Node>,
        pulses: Box<Node>,
        steps: Box<Node>,
        rotation: Box<Node>,
    },
    /// `a?0.2`
    Degrade(Box<Node>, f64),
}

#[derive(Debug, Clone)]
pub(super) struct Step {
    pub node: Node,
    pub weight: Fraction,
}

/// Ce que coûte un motif, pour refuser ceux qui bloqueraient le programme.
pub(super) struct Cost {
    /// Le nombre de `Node`, pour la mémoire.
    pub size: usize,
    /// Le nombre de `Node` imbriqués : l'interroger descend d'autant d'appels de fonction.
    pub depth: usize,
    /// Le plus grand nombre de notes d'un cycle, à peu près, pour le temps de calcul.
    pub density: f64,
}

impl Node {
    pub fn number(value: i64) -> Self {
        Self::Atom(Atom::Number(value.into()))
    }

    pub fn into_pattern(self) -> Pattern<Atom> {
        Builder { next_seed: 0 }.build(self)
    }

    /// Appelle `visit` pour chaque valeur.
    pub fn for_each_atom(&self, visit: &mut impl FnMut(&Atom)) {
        match self {
            Self::Rest => {}
            Self::Atom(atom) => visit(atom),
            Self::Sequence(steps) | Self::Alternate(steps) => steps.iter().for_each(|step| step.node.for_each_atom(visit)),
            Self::Stack(nodes) | Self::Choice(nodes) => nodes.iter().for_each(|node| node.for_each_atom(visit)),
            Self::Fast(node, _) | Self::Slow(node, _) | Self::Euclid { node, .. } | Self::Degrade(node, _) => node.for_each_atom(visit),
        }
    }

    /// La plus grande valeur. Les réglages sont déjà vérifiés quand on l'appelle : ce sont tous des nombres.
    fn max_number(&self) -> f64 {
        let mut max = 0.0f64;
        self.for_each_atom(&mut |atom| {
            if let Atom::Number(number) = atom {
                max = max.max(number.to_f64());
            }
        });
        max
    }

    /// La plus petite valeur, elle aussi parmi des nombres.
    fn min_number(&self) -> f64 {
        let mut min = f64::INFINITY;
        self.for_each_atom(&mut |atom| {
            if let Atom::Number(number) = atom {
                min = min.min(number.to_f64());
            }
        });
        min
    }

    pub fn cost(&self) -> Cost {
        // Les enfants, et ce qu'ils font de la densité de chacun.
        let (children, density) = match self {
            Self::Rest => (Vec::new(), 0.0),
            Self::Atom(_) => (Vec::new(), 1.0),
            Self::Sequence(steps) => {
                let costs: Vec<Cost> = steps.iter().map(|step| step.node.cost()).collect();
                let density = costs.iter().map(|cost| cost.density).sum();
                (costs, density)
            }
            Self::Alternate(steps) => {
                let costs: Vec<Cost> = steps.iter().map(|step| step.node.cost()).collect();
                // Un motif de poids 1/2 ne dure qu'un demi-cycle : ses notes sont deux fois plus serrées.
                let density = costs.iter().zip(steps).map(|(cost, step)| cost.density / step.weight.to_f64().min(1.0)).fold(0.0, f64::max);
                (costs, density)
            }
            Self::Stack(nodes) | Self::Choice(nodes) => {
                let costs: Vec<Cost> = nodes.iter().map(Node::cost).collect();
                let density = costs.iter().map(|cost| cost.density).sum();
                (costs, density)
            }
            // Un réglage qui change souvent compte aussi : chacune de ses valeurs interroge le motif.
            Self::Fast(node, factor) => {
                let costs = vec![node.cost(), factor.cost()];
                let density = costs[0].density * factor.max_number().max(1.0) + costs[1].density;
                (costs, density)
            }
            Self::Slow(node, factor) => {
                let costs = vec![node.cost(), factor.cost()];
                let density = costs[0].density / factor.min_number().min(1.0) + costs[1].density;
                (costs, density)
            }
            Self::Euclid { node, pulses, steps, rotation } => {
                let costs = vec![node.cost(), pulses.cost(), steps.cost(), rotation.cost()];
                let settings: f64 = costs[1..].iter().map(|cost| cost.density.max(1.0)).product();
                let density = (costs[0].density + steps.max_number()) * settings;
                (costs, density)
            }
            Self::Degrade(node, _) => {
                let costs = vec![node.cost()];
                let density = costs[0].density;
                (costs, density)
            }
        };

        Cost {
            size: children.iter().fold(1, |size: usize, cost| size.saturating_add(cost.size)),
            depth: 1 + children.iter().map(|cost| cost.depth).max().unwrap_or(0),
            density,
        }
    }
}

/// Donne un tirage différent à chaque `?` et à chaque `|`, y compris dans les copies de `a?!4`. Sans cela, elles partiraient toutes ensemble.
struct Builder {
    next_seed: u64,
}

impl Builder {
    fn build(&mut self, node: Node) -> Pattern<Atom> {
        match node {
            Node::Rest => Pattern::silence(),
            Node::Atom(atom) => Pattern::pure(atom),
            Node::Sequence(steps) => Pattern::sequence(self.build_steps(steps)),
            Node::Alternate(steps) => Pattern::alternate(self.build_steps(steps)),
            Node::Stack(nodes) => Pattern::stack(self.build_all(nodes)),
            Node::Choice(nodes) => {
                let seed = self.seed();
                Pattern::choose(self.build_all(nodes), seed)
            }
            Node::Fast(node, factor) => self.build_speed(*node, *factor, |factor| factor),
            Node::Slow(node, factor) => self.build_speed(*node, *factor, |factor| Fraction::ONE / factor),
            Node::Euclid { node, pulses, steps, rotation } => {
                let (pulses, steps, rotation) = (self.build_numbers(*pulses), self.build_numbers(*steps), self.build_numbers(*rotation));
                let rhythm = pulses.map(move |pulses| {
                    let rotation = rotation.clone();
                    steps.clone().map(move |steps| rotation.clone().map(move |rotation| rhythm(pulses, steps, rotation))).flatten()
                });
                self.build(*node).with_rhythm(rhythm.flatten().flatten())
            }
            Node::Degrade(node, amount) => {
                let seed = self.seed();
                self.build(*node).degrade(amount, seed)
            }
        }
    }

    fn build_all(&mut self, nodes: Vec<Node>) -> Vec<Pattern<Atom>> {
        nodes.into_iter().map(|node| self.build(node)).collect()
    }

    fn build_steps(&mut self, steps: Vec<Step>) -> Vec<(Fraction, Pattern<Atom>)> {
        steps.into_iter().map(|step| (step.weight, self.build(step.node))).collect()
    }

    /// La vitesse est elle-même un motif, puisqu'elle peut changer.
    fn build_speed(&mut self, node: Node, factor: Node, to_speed: impl Fn(Fraction) -> Fraction + Send + Sync + 'static) -> Pattern<Atom> {
        let pattern = self.build(node);
        self.build_numbers(factor).map(move |factor| pattern.clone().fast(to_speed(factor))).flatten()
    }

    /// Un réglage. La lecture a déjà refusé tout ce qui n'est pas un nombre.
    fn build_numbers(&mut self, node: Node) -> Pattern<Fraction> {
        self.build(node).map(|atom| match atom {
            Atom::Number(number) => number,
            Atom::Word(_) | Atom::List(_) => unreachable!("un réglage qui n'est pas un nombre est refusé à la lecture"),
        })
    }

    fn seed(&mut self) -> u64 {
        self.next_seed += 1;
        self.next_seed
    }
}

/// Un cycle de rythme euclidien. La lecture garantit des nombres entiers, positifs sauf la rotation.
fn rhythm(pulses: Fraction, steps: Fraction, rotation: Fraction) -> Pattern<bool> {
    let beats = euclid(pulses.floor() as usize, steps.floor() as usize, rotation.floor());
    Pattern::sequence(beats.into_iter().map(|beat| (Fraction::ONE, Pattern::pure(beat))).collect())
}

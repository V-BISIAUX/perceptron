use crate::apprentissage::Lettre;
use crate::motif::Motif;
use crate::perceptron::Perceptron;

const N_ESSAIS: usize = 1000;

fn bruiter(motif: &Motif, p: f64) -> Motif {
    let mut copie = *motif;
    for pixel in copie.iter_mut() {
        if rand::random_bool(p) {
            *pixel = 1.0 - *pixel;
        }
    }
    copie
}

fn taux_reussite(reseau: &Perceptron, p: f64) -> f64 {
    let mut reussites = 0;
    for _ in 0..N_ESSAIS {
        for lettre in [Lettre::A, Lettre::C] {
            let bruite = bruiter(lettre.motif(), p);
            if reseau.propager(&bruite) == lettre.cible() {
                reussites += 1;
            }
        }
    }
    reussites as f64 / (2 * N_ESSAIS) as f64
}

/// Pour p de 0 à 0.5 : (p, taux du réseau séquentiel, taux du réseau alterné).
pub fn courbe(seq: &Perceptron, alt: &Perceptron) -> Vec<(f64, f64, f64)> {
    (0..=25)
        .map(|k| {
            let p = k as f64 * 0.02;
            (p, taux_reussite(seq, p), taux_reussite(alt, p))
        })
        .collect()
}
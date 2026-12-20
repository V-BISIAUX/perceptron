use crate::motif::{Motif, A, C};
use crate::perceptron::{Perceptron, N_SORTIES};

use std::fmt;

const MAX_ITERATIONS: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Lettre {
    A,
    C,
}

impl Lettre {
    pub fn motif(self) -> &'static Motif {
        match self {
            Lettre::A => &A,
            Lettre::C => &C,
        }
    }

    pub fn cible(self) -> [u8; N_SORTIES] {
        match self {
            Lettre::A => [1, 0],
            Lettre::C => [0, 1],
        }
    }
}

impl fmt::Display for Lettre {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Lettre::A => write!(f, "A"),
            Lettre::C => write!(f, "C"),
        }
    }
}

fn erreur(cible: [u8; N_SORTIES], resultat: [u8; N_SORTIES]) -> [i8; N_SORTIES] {
    let mut e = [0i8; N_SORTIES];
    for i in 0..N_SORTIES {
        e[i] = cible[i] as i8 - resultat[i] as i8;
    }
    e
}

fn erreur_motif(reseau: &Perceptron, lettre: Lettre) -> [i8; N_SORTIES] {
    erreur(lettre.cible(), reseau.propager(lettre.motif()))
}

pub fn est_correct(reseau: &Perceptron) -> bool {
    erreur_motif(reseau, Lettre::A) == [0; N_SORTIES] && erreur_motif(reseau, Lettre::C) == [0; N_SORTIES]
}


pub struct Etape {
    pub presente: Option<Lettre>,
    pub erreur_a: [i8; N_SORTIES],
    pub erreur_c: [i8; N_SORTIES],
}

fn mesurer(reseau: &Perceptron, presente: Option<Lettre>) -> Etape {
    Etape {
        presente,
        erreur_a: erreur_motif(reseau, Lettre::A),
        erreur_c: erreur_motif(reseau, Lettre::C),
    }
}

pub fn methode_sequentielle (mu: f32) -> (Perceptron, Vec<Etape>) {
    let mut reseau = Perceptron::new();
    let mut historique = vec! [mesurer(&reseau, None)];

    for lettre in [Lettre::A, Lettre::C] {
        for _ in 0..MAX_ITERATIONS {
            if erreur_motif(&reseau, lettre) == [0; N_SORTIES] {
                break;
            }
            reseau.apprendre(lettre.motif(), lettre.cible(), mu);
            historique.push(mesurer(&reseau, Some(lettre)));
        }
    }
    (reseau, historique)
}

pub fn methode_alterne(mu: f32) -> (Perceptron, Vec<Etape>) {
    let mut reseau = Perceptron::new();
    let mut historique = vec![mesurer(&reseau, None)];

    'tours: for _ in 0..MAX_ITERATIONS {
        for lettre in [Lettre::A, Lettre::C] {
            if est_correct(&reseau) {
                break 'tours;
            }
            reseau.apprendre(lettre.motif(), lettre.cible(), mu);
            historique.push(mesurer(&reseau, Some(lettre)));
        }
    }
    (reseau, historique)
}
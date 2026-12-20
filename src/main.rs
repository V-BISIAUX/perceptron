mod motif;
mod perceptron;
mod apprentissage;
mod export;

use std::fs;

use motif::{Motif, A, C};
use apprentissage::Etape;

fn afficher(m: &Motif) {
    for ligne in m.chunks(5) {
        let s: String = ligne.iter().map(|&p| if p > 0.5 { '#' } else { '.' }).collect();
        println!("{s}");
    }
}

fn afficher_historique (titre: &str, historique: &[Etape]) {
    println!("{titre}");
    for (i, e) in historique.iter().enumerate() {
        let lettre = e.presente.map_or("-".to_string(), |l| l.to_string());
        println!("étape {i} ({lettre}) : A = {:?}  C = {:?}", e.erreur_a, e.erreur_c);
    }
}

fn main() {
    println!("Motif A :");
    afficher(&A);
    println!("Motif C :");
    afficher(&C);

    let mu = 0.8;

    let (reseau1, historique1) = apprentissage::methode_sequentielle(mu);
    afficher_historique("Méthode séquentielle", &historique1);
    println!("réseau correct : {}\n", apprentissage::est_correct(&reseau1));

    let (reseau2, historique2) = apprentissage::methode_alterne(mu);
    afficher_historique("Méthode alternée", &historique2);
    println!("réseau correct : {}", apprentissage::est_correct(&reseau2));

    fs::create_dir_all("resultats").expect("Impossible de creer le dossier resultats");

    export::ecrire_matrice("resultats/motifs.csv", &[A, C]).expect("Export motifs impossible");

    export::ecrire_historique("resultats/historique_seq.csv", &historique1)
        .expect("Export historique seq impossible");
    export::ecrire_matrice("resultats/poids_seq.csv", &reseau1.poids)
        .expect("Export poids seq impossible");

    export::ecrire_historique("resultats/historique_alt.csv", &historique2)
        .expect("Export historique alt impossible");
    export::ecrire_matrice("resultats/poids_alt.csv", &reseau2.poids)
        .expect("Export poids alt impossible");
}
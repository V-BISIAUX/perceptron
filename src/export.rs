use std::fs::File;
use std::io::{self, Write};

use crate::apprentissage::{Etape, Lettre};
use crate::motif::N_ENTREES;

fn texte_lettre(presente: Option<Lettre>) -> String {
    presente.map_or("-".to_string(), |l| l.to_string())
}

pub fn ecrire_historique(chemin: &str, historique: &[Etape]) -> io::Result<()> {
    let mut fichier = File::create(chemin)?;
    writeln!(fichier, "etape,lettre,err_a0,err_a1,err_c0,err_c1")?;
    for (i, e) in historique.iter().enumerate() {
        writeln!(
            fichier,
            "{},{},{},{},{},{}",
            i,
            texte_lettre(e.presente),
            e.erreur_a[0],
            e.erreur_a[1],
            e.erreur_c[0],
            e.erreur_c[1]
        )?;
    }
    Ok(())
}

pub fn ecrire_matrice(chemin: &str, matrice: &[[f32; N_ENTREES]]) -> io::Result<()> {
    let mut fichier = File::create(chemin)?;
    for ligne in matrice {
        let texte: Vec<String> = ligne.iter().map(|v| v.to_string()).collect();
        writeln!(fichier, "{}", texte.join(","))?;
    }
    Ok(())
}

pub fn ecrire_bruit(chemin: &str, courbe: &[(f64, f64, f64)]) -> io::Result<()> {
    let mut fichier = File::create(chemin)?;
    writeln!(fichier, "p,seq,alt")?;
    for (p, seq, alt) in courbe {
        writeln!(fichier, "{p},{seq},{alt}")?;
    }
    Ok(())
}
use std::process::Command;

pub fn lancer_plots() {
    let ok = Command::new("python3")
        .arg("plots.py")
        .status()
        .is_ok_and(|s| s.success());

    if ok {
        println!("Graphiques générés dans resultats/");
    } else {
        eprintln!("Échec : impossible de générer les graphiques.");
    }
}
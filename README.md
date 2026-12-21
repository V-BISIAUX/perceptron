# Perceptron: classifying the letters A and C

TD 3 (Artificial Intelligence, Master 1 I&ISC, CY Cergy Paris University).

A single-layer perceptron learns to tell the letters **A** and **C** apart on a 4x5 pixel grid.
The network and the experiments are written in **Rust**. All plots are made with **Python** (`numpy` + `matplotlib`).

## Requirements

- **Rust** (with `cargo`), installed through [rustup](https://rustup.rs).
- **Python 3** (3.8 or newer) with `numpy` and `matplotlib` (version 3.5 or newer):

  ```bash
  # Debian / Ubuntu / WSL
  sudo apt install python3-numpy python3-matplotlib

  # Other systems
  pip install numpy matplotlib
  ```

The Rust crate `rand` is downloaded automatically by `cargo`.

## How to run

From the project root (the folder containing `Cargo.toml`):

```bash
cargo run
```

The program:

1. trains the network with the two methods (sequential and alternating),
2. runs the noise test on the trained networks,
3. writes the results as CSV files in `resultats/`,
4. launches `plots.py`, which generates the images in the same folder.

To change the learning rate, edit `mu` in `src/main.rs` (line 22) and run again.
To redraw the plots without retraining: `python3 plots.py`.

## Output (`resultats/`)

| File | Content |
|---|---|
| `motifs.csv` / `motifs.png` | The two patterns (A and C) |
| `historique_seq.csv`, `historique_alt.csv` | Signed error on A and C after each learning step |
| `erreurs_seq.png`, `erreurs_alt.png` | Error curves of each method |
| `poids_seq.csv`, `poids_alt.csv` / `poids.png` | Final weights of each neuron |
| `bruit.csv` / `bruit.png` | Success rate versus noise probability |

## Code files

| File | Purpose |
|---|---|
| `src/main.rs` | Entry point: runs both learning methods, the noise test, the CSV export, then the plots |
| `src/motif.rs` | The 4x5 patterns of A and C (20 values each) |
| `src/perceptron.rs` | The network : `propager` (output computation) and `apprendre` (weight update) |
| `src/apprentissage.rs` | The `Lettre` type (A or C), the signed error, and the two learning methods with their step-by-step history |
| `src/bruit.rs` | Noise test: flips each pixel with probability `p` and measures the success rate |
| `src/export.rs` | Writes the history, weights, patterns and noise results to CSV files |
| `src/python.rs` | Launches `plots.py` from Rust |
| `plots.py` | Reads the CSV files with `numpy` and draws all the figures with `matplotlib` |

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt
import numpy as np


def tracer_motifs():
    motifs = np.loadtxt("resultats/motifs.csv", delimiter=",").reshape(2, 4, 5)
    fig, axes = plt.subplots(1, 2)
    for ax, motif, nom in zip(axes, motifs, "AC"):
        ax.imshow(motif, cmap="gray_r")
        ax.set_title(f"Motif {nom}")
    fig.savefig("resultats/motifs.png")


def tracer_erreurs(nom):
    d = np.genfromtxt(f"resultats/historique_{nom}.csv", delimiter=",",
                      names=True, dtype=None, encoding="utf-8")
    fig, axes = plt.subplots(2, 1)
    for ax, motif in zip(axes, "ac"):
        ax.plot(d["etape"], d[f"err_{motif}0"], "o-", markersize=9, label="neurone A")
        ax.plot(d["etape"], d[f"err_{motif}1"], "s--", markersize=5, label="neurone C")
        ax.set_yticks([-1, 0, 1], ["-1 fausse alerte", "0 correct", "+1 raté"])
        ax.set_ylim(-1.3, 1.3)
        ax.set_title(f"Erreurs quand on présente {motif.upper()}")
        ax.grid(alpha=0.3)
        ax.legend()
        ax.set_xticks(d["etape"], d["lettre"])
        ax.set_xlabel("lettre ayant servi pour l'apprentissage")
    fig.suptitle(nom)
    fig.tight_layout()
    fig.savefig(f"resultats/erreurs_{nom}.png")


def tracer_poids():
    fig, axes = plt.subplots(2, 2)
    for ligne, nom in enumerate(["seq", "alt"]):
        poids = np.loadtxt(f"resultats/poids_{nom}.csv", delimiter=",").reshape(2, 4, 5)
        for col, neurone in enumerate("AC"):
            m = np.abs(poids[col]).max()
            im = axes[ligne, col].imshow(poids[col], cmap="bwr", vmin=-m, vmax=m)
            axes[ligne, col].set_title(f"{nom} - neurone {neurone}")
            fig.colorbar(im, ax=axes[ligne, col])
    fig.tight_layout()
    fig.savefig("resultats/poids.png")

def tracer_bruit():
    d = np.genfromtxt("resultats/bruit.csv", delimiter=",", names=True)
    fig, ax = plt.subplots()
    ax.plot(d["p"], d["seq"], "o-", label="méthode séquentielle")
    ax.plot(d["p"], d["alt"], "s--", label="méthode alternée")
    ax.set_xlabel("probabilité d'inversion d'un pixel (p)")
    ax.set_ylabel("taux de bonnes réponses")
    ax.set_ylim(0, 1.05)
    ax.grid(alpha=0.3)
    ax.legend()
    fig.savefig("resultats/bruit.png")


tracer_motifs()
tracer_erreurs("seq")
tracer_erreurs("alt")
tracer_poids()
tracer_bruit()
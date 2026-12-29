"""Shared look of the charts: colors checked for color blindness, thin marks, quiet axes."""
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

IMG = Path(__file__).resolve().parents[1] / "img"
INK, SOFT, GRID, PAPER = "#191919", "#666666", "#e4e4e4", "#ffffff"
BLUE, ORANGE, AQUA, YELLOW, MAGENTA, GREEN, VIOLET, RED = (
    "#257de0", "#f47230", "#00b894", "#f2a600", "#ee7fac", "#008a17", "#6a4ce2", "#ec4647")
SERIES = [BLUE, ORANGE, AQUA, YELLOW, MAGENTA, GREEN, VIOLET, RED]
DIVERGING = matplotlib.colors.LinearSegmentedColormap.from_list(
    "rb", ["#ec4647", "#f7b3b3", "#efefef", "#9dc8f7", "#257de0"])
SEQUENTIAL = matplotlib.colors.LinearSegmentedColormap.from_list(
    "b", ["#f3f8fe", "#cce3fd", "#84b9f3", "#338ced", "#1b64be", "#0e3d7e"])

plt.rcParams.update({
    "font.family": ["Liberation Sans", "DejaVu Sans"], "font.size": 10.5,
    "text.color": INK, "axes.labelcolor": SOFT, "xtick.color": SOFT, "ytick.color": SOFT,
    "axes.edgecolor": "#bdbdbd", "axes.spines.top": False, "axes.spines.right": False,
    "axes.grid": True, "axes.axisbelow": True, "grid.color": GRID, "grid.linewidth": 0.8,
    "axes.titlesize": 11.5, "axes.titleweight": "bold", "axes.titlelocation": "left",
    "xtick.major.size": 0, "ytick.major.size": 0, "lines.linewidth": 2,
    "lines.solid_capstyle": "round", "legend.frameon": False, "figure.facecolor": PAPER,
    "axes.facecolor": PAPER, "savefig.facecolor": PAPER})


def pct(ax, axis="y", digits=0, sign=False):
    """Shows shares as percent."""
    f = matplotlib.ticker.FuncFormatter(
        lambda v, _: f"{v * 100:{'+' if sign and abs(v) > 1e-9 else ''}.{digits}f}%")
    getattr(ax, axis + "axis").set_major_formatter(f)


def finish(fig, name, title, note, top=None):
    """Adds title and note, and saves the picture."""
    w, h = fig.get_size_inches()
    fig.tight_layout(rect=(0, 0.02 + 0.16 / h, 1, 1 - (top or 0.82) / h), h_pad=1.8, w_pad=1.8)
    fig.text(0.14 / w, 1 - 0.14 / h, title, fontsize=15, fontweight="bold", va="top")
    fig.text(0.14 / w, 1 - 0.47 / h, note, fontsize=10.5, color=SOFT, va="top")
    IMG.mkdir(exist_ok=True)
    fig.savefig(IMG / f"{name}.png", dpi=130, pil_kwargs={"optimize": True})
    plt.close(fig)
    print(name)

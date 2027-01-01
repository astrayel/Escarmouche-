"""Compare les journaux du banc Rust et des deux caméras, en produisant du Markdown."""
import argparse
import json
from pathlib import Path


def records(path, prefix=""):
    for line in path.read_text(encoding="utf-8-sig").splitlines():
        if line.strip() and line.startswith(prefix):
            row = json.loads(line[len(prefix):])
            key = tuple(row[k] for k in ("units", "case", "ticks", "seed"))
            yield key, row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("simulation", type=Path)
    parser.add_argument("views", type=Path, nargs="+")
    parser.add_argument("--before", type=Path)
    args = parser.parse_args()
    sim = dict(records(args.simulation))
    before = dict(records(args.before)) if args.before else {}
    views = {}
    for path in args.views:
        for key, row in records(path, "MASS "):
            view = row["view"]
            if key not in sim or (key, view) in views:
                raise SystemExit(f"Essai inconnu ou répété {key} {view}")
            views[key, view] = row
    if not sim or (args.before and sim.keys() != before.keys()):
        raise SystemExit("Simulation vide ou scénarios différents")
    print("| Unités | Cas | Pas | Graine | Avant ms | Moy. ms | P95 ms | Max ms | Images/s G / P | Pas/s G / P | GPU ms G / P | VRAM Mio | Empreinte |")
    print("|---:|:---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|:---|")
    for key, row in sorted(sim.items()):
        cameras = [views.get((key, view)) for view in ("ensemble", "proche")]
        if not all(cameras):
            raise SystemExit(f"Caméra manquante {key}")
        previous = before.get(key)
        if any(other["hash"] != row["hash"] for other in cameras + ([previous] if previous else [])):
            raise SystemExit(f"Empreintes différentes {key}")
        def pair(field):
            return " / ".join(f"{r[field]:.2f}" if r[field] is not None else "—" for r in cameras)
        peak = max(r["video_bytes"] for r in cameras) / 2**20
        cells = [*key, f"{previous['mean_ms']:.2f}" if previous else "—",
                 *(f"{row[k]:.2f}" for k in ("mean_ms", "p95_ms", "max_ms")),
                 pair("fps"), pair("tps"), pair("gpu_ms"), round(peak), row["hash"]]
        print("| " + " | ".join(map(str, cells)) + " |")


if __name__ == "__main__":
    main()

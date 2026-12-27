"""Escribe las licencias de las bibliotecas y tipos de letra que van dentro del ejecutable."""
import json
import re
import subprocess
from pathlib import Path


def cargo(*args):
    return subprocess.run(["cargo", *args, "--locked"], check=True, capture_output=True, text=True).stdout


usadas = set(cargo("tree", "-e", "normal", "--prefix", "none", "-f", "{p}").splitlines())
usadas = {tuple(linea.split()[:2]) for linea in usadas if linea}
metadatos = json.loads(cargo("metadata", "--format-version", "1"))
print("ICO Adventures incluye estas bibliotecas y tipos de letra, cada una con su licencia.")
textos = {}
for p in sorted(metadatos["packages"], key=lambda p: (p["name"], p["version"])):
    if (p["name"], "v" + p["version"]) not in usadas or p["source"] is None:
        continue
    nombre = f"{p['name']} {p['version']}"
    print(f"\n{nombre}: {p['license'] or 'ver su licencia'}\n  {p['repository'] or ''}")
    for f in sorted(Path(p["manifest_path"]).parent.rglob("*")):
        if f.is_file() and re.match(r"(licen[cs]e|copying|notice|copyright|ofl|ufl)", f.name, re.I) and f.suffix != ".rs":
            texto = f.read_text(errors="replace").strip()
            textos.setdefault(texto, []).append(f"{nombre} ({f.name})")
for texto, de in textos.items():
    print("\n" + "=" * 80 + "\n" + "\n".join(de) + "\n" + "-" * 80 + "\n" + texto)

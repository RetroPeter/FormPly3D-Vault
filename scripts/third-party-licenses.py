#!/usr/bin/env python3
"""Schreibt THIRD_PARTY_LICENSES.md: jede Bibliothek, die in der Windows-Fassung von
FormPly3D Vault steckt, mit Version, Urhebern, Lizenz und vollem Lizenztext.

Die Liste kommt aus `cargo metadata` (nur, was wirklich in die Exe gelinkt wird, keine
Test- und Build-Werkzeuge); die Texte aus den Quellpaketen in ~/.cargo/registry. Dazu die
Teile, die keine Rust-Pakete sind: SQLite (in rusqlite enthalten), die Schriften von egui
und NSIS (nur im Setup).

    python3 scripts/third-party-licenses.py            # schreibt THIRD_PARTY_LICENSES.md
    python3 scripts/third-party-licenses.py --check    # Fehler, wenn die Datei veraltet ist
"""
import hashlib
import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TARGET = "x86_64-pc-windows-gnu"
OUT = os.path.join(ROOT, "THIRD_PARTY_LICENSES.md")
NAMES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE", "COPYRIGHT")

MIT = """Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE."""


def metadata():
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--offline", "--filter-platform", TARGET],
        cwd=ROOT, check=True, capture_output=True, text=True,
    ).stdout
    m = json.loads(out)
    ws = set(m["workspace_members"])
    nodes = {n["id"]: n for n in m["resolve"]["nodes"]}
    pkgs = {p["id"]: p for p in m["packages"]}
    seen, stack = set(), list(ws)
    while stack:
        i = stack.pop()
        if i in seen:
            continue
        seen.add(i)
        for d in nodes[i]["deps"]:
            # only what is linked into the program (no dev or build dependencies)
            if any(k["kind"] is None for k in d["dep_kinds"]):
                stack.append(d["pkg"])
    # the FormPly3D Sync client is our own, not a third party's
    return sorted((pkgs[i] for i in seen - ws if pkgs[i]["name"] != "formply-sync"), key=lambda p: (p["name"].lower(), p["version"]))


def files_of(pkg):
    d = os.path.dirname(pkg["manifest_path"])
    found = []
    for name in sorted(os.listdir(d)):
        if name.upper().startswith(NAMES) and os.path.isfile(os.path.join(d, name)):
            found.append((name, os.path.join(d, name)))
    if pkg["name"] == "epaint_default_fonts":
        fonts = os.path.join(d, "fonts")
        for name in sorted(os.listdir(fonts)):
            if name.endswith(".txt"):
                found.append(("fonts/" + name, os.path.join(fonts, name)))
    return found


def read(path):
    with open(path, encoding="utf-8", errors="replace") as f:
        return f.read().strip("\n")


def apache_text(pkgs):
    for p in pkgs:
        for name, path in files_of(p):
            t = read(path)
            if "Apache License" in t and "Version 2.0" in t and "TERMS AND CONDITIONS" in t:
                return t
    raise SystemExit("kein Apache-2.0-Text gefunden")


def bsl_text(pkgs):
    for p in pkgs:
        for name, path in files_of(p):
            t = read(path)
            if "Boost Software License" in t:
                return t
    raise SystemExit("kein BSL-1.0-Text gefunden")


def fallback(pkg, pkgs):
    """For packages that ship no licence file: the standard text of their licence."""
    lic = pkg["license"] or ""
    who = ", ".join(pkg["authors"]) or "the " + pkg["name"] + " authors"
    if "MIT" in lic:
        return [("MIT (Standardtext, im Paket ohne Lizenzdatei)", f"Copyright (c) {who}\n\n{MIT}")]
    if lic.startswith("Apache-2.0"):
        return [("Apache-2.0 (Standardtext, im Paket ohne Lizenzdatei)", apache_text(pkgs))]
    if lic.startswith("BSL-1.0"):
        return [("BSL-1.0 (Standardtext, im Paket ohne Lizenzdatei)", bsl_text(pkgs))]
    raise SystemExit(f"{pkg['name']}: keine Lizenzdatei und kein Standardtext für {lic}")


def sqlite_text(pkgs):
    for p in pkgs:
        if p["name"] == "libsqlite3-sys":
            h = os.path.join(os.path.dirname(p["manifest_path"]), "sqlite3", "sqlite3.h")
            head = read(h).split("*************")[0]
            return "\n".join(line.lstrip("*").rstrip() for line in head.splitlines()[1:]).strip()
    return None


NSIS = "/usr/share/doc/nsis/copyright"


def build():
    pkgs = metadata()
    seen_texts = {}
    out = []
    w = out.append
    w("# Lizenzen der Bestandteile Dritter / Third-party licenses")
    w("")
    w("FormPly3D Vault enthält die folgenden freien Bestandteile anderer Urheber. Sie stehen")
    w("unter ihren eigenen Lizenzen, deren Texte unten vollständig folgen. Diese Datei wird mit")
    w("`scripts/third-party-licenses.py` aus den tatsächlich verwendeten Paketen erzeugt.")
    w("")
    w("FormPly3D Vault contains the following free components by other authors. They are under")
    w("their own licences, whose full texts follow below. This file is generated by")
    w("`scripts/third-party-licenses.py` from the packages actually used.")
    w("")
    w(f"## Übersicht / Overview ({len(pkgs)} Rust-Pakete / Rust packages, dazu / plus SQLite, egui-Schriften / fonts, NSIS)")
    w("")
    w("| Paket / Package | Version | Lizenz / Licence |")
    w("|---|---|---|")
    for p in pkgs:
        w(f"| [{p['name']}](#{anchor(p)}) | {p['version']} | {p['license'] or '–'} |")
    w("| [SQLite](#sqlite) | in libsqlite3-sys | Public Domain |")
    w("| [NSIS](#nsis) (nur Setup / setup only) | 3 | Zlib u. a. / and others |")
    w("")
    w("## Lizenztexte / Licence texts")
    for p in pkgs:
        w("")
        w(f'<a id="{anchor(p)}"></a>')
        w(f"### {p['name']} {p['version']}")
        w("")
        meta = []
        if p["authors"]:
            meta.append("Urheber / Authors: " + ", ".join(p["authors"]))
        if p.get("repository"):
            meta.append("Quelle / Source: " + p["repository"])
        meta.append("Lizenz / Licence: " + (p["license"] or "–"))
        w("  \n".join(meta))
        texts = [(n, read(path)) for n, path in files_of(p)] or fallback(p, pkgs)
        for name, text in texts:
            key = hashlib.sha256(text.encode()).hexdigest()
            w("")
            if key in seen_texts:
                w(f"*{name}:* gleicher Text wie bei / same text as [{seen_texts[key][0]}](#{seen_texts[key][1]}).")
                continue
            seen_texts[key] = (f"{p['name']} {p['version']}", anchor(p))
            w(f"*{name}:*")
            w("")
            w("```text")
            w(text.replace("```", "'''"))
            w("```")
    sq = sqlite_text(pkgs)
    if sq:
        w("")
        w('<a id="sqlite"></a>')
        w("### SQLite")
        w("")
        w("Enthalten in libsqlite3-sys (rusqlite, „bundled“). / Bundled through libsqlite3-sys.")
        w("")
        w("```text")
        w(sq)
        w("```")
    if os.path.exists(NSIS):
        w("")
        w('<a id="nsis"></a>')
        w("### NSIS (Nullsoft Scriptable Install System)")
        w("")
        w("Nur im Setup-Programm, nicht in FormPly3D Vault selbst. / Only in the setup program, not in FormPly3D Vault itself.")
        w("")
        w("```text")
        w(read(NSIS))
        w("```")
    return "\n".join(out) + "\n"


def anchor(p):
    return "lic-" + p["name"].replace("_", "-") + "-" + p["version"].replace(".", "-")


if __name__ == "__main__":
    text = build()
    if "--check" in sys.argv:
        current = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if current != text:
            raise SystemExit("THIRD_PARTY_LICENSES.md ist veraltet: python3 scripts/third-party-licenses.py")
        print("THIRD_PARTY_LICENSES.md ist aktuell")
    else:
        with open(OUT, "w", encoding="utf-8") as f:
            f.write(text)
        print(f"THIRD_PARTY_LICENSES.md geschrieben ({len(text) // 1024} KB)")

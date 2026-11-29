#!/usr/bin/env python3
import os
import re
import sys
import shutil
import subprocess

CS_DIR = "/Users/carmeloviavattene/development/CS4D/Califfo"

def run(cmd):
    print(f"\n>>> {' '.join(cmd)}")
    subprocess.run(cmd, check=True)

def get_current_version():
    txt = open("src/updater.rs", encoding="utf-8").read()
    m = re.search(r'CURRENT_VERSION:\s*&str\s*=\s*"(\d+\.\d+\.\d+\.\d+)"', txt)
    if not m:
        raise RuntimeError("Impossibile trovare CURRENT_VERSION in src/updater.rs")
    return m.group(1)

def bump_version(ver):
    parts = [int(x) for x in ver.split(".")]
    # Incrementa il terzo numero: es. 1.8.1.0 -> 1.8.2.0
    parts[2] += 1
    parts[3] = 0
    return ".".join(str(x) for x in parts)

def update_files(old_ver, new_ver):
    for root, _, files in os.walk("src"):
        for fn in files:
            if fn.endswith(".rs"):
                p = os.path.join(root, fn)
                txt = open(p, encoding="utf-8").read()
                if old_ver in txt:
                    open(p, "w", encoding="utf-8").write(txt.replace(old_ver, new_ver))
                    print(f"[OK] Aggiornato {p} -> {new_ver}")

    if os.path.exists("README.md"):
        r = open("README.md", encoding="utf-8").read()
        open("README.md", "w", encoding="utf-8").write(r.replace(old_ver, new_ver))

    if os.path.exists("Cargo.toml"):
        c = open("Cargo.toml", encoding="utf-8").read()
        old_3 = ".".join(old_ver.split(".")[:3])
        new_3 = ".".join(new_ver.split(".")[:3])
        c = c.replace(f'version = "{old_3}"', f'version = "{new_3}"')
        open("Cargo.toml", "w", encoding="utf-8").write(c)
        print(f"[OK] Aggiornato Cargo.toml -> {new_3}")

def copy_extras(dest_dirs):
    if not os.path.isdir(CS_DIR):
        return
    for base_search in [CS_DIR, os.path.join(CS_DIR, "bin", "Release"), os.path.join(CS_DIR, "bin", "Debug")]:
        es_src = os.path.join(base_search, "Esempi validazione")
        if os.path.isdir(es_src):
            for d in dest_dirs:
                shutil.copytree(es_src, os.path.join(d, "Esempi validazione"), dirs_exist_ok=True)
            break
    allowed_pdfs = [
        "Califfo - Manuale teorico 2020.03.28.pdf",
        "Manuale di validazione 2015.02.12 + segnalibri.pdf",
    ]
    for fn in allowed_pdfs:
        for base_search in [CS_DIR, os.path.join(CS_DIR, "bin", "Release"), os.path.join(CS_DIR, "bin", "Debug")]:
            src_doc = os.path.join(base_search, fn)
            if os.path.isfile(src_doc):
                for d in dest_dirs:
                    shutil.copy2(src_doc, os.path.join(d, fn))
                print(f"[OK] Allegato manuale: {fn}")
                break
    for base_search in [CS_DIR, os.path.join(CS_DIR, "bin", "Release"), os.path.join(CS_DIR, "bin", "Debug")]:
        ini_src = os.path.join(base_search, "Califfo.INI")
        if os.path.isfile(ini_src):
            for d in dest_dirs:
                shutil.copy2(ini_src, os.path.join(d, "Califfo.INI"))
            break

def build_packages(ver):
    shutil.rmtree("dist", ignore_errors=True)
    os.makedirs("dist", exist_ok=True)

    # 1. Pacchetto macOS
    mac_root = f"dist/CALIFFO-{ver}-macOS"
    app_dir = os.path.join(mac_root, "CALIFFO.app")
    contents = os.path.join(app_dir, "Contents")
    macos_dir = os.path.join(contents, "MacOS")
    res_dir = os.path.join(contents, "Resources")
    iconset = "dist/AppIcon.iconset"

    os.makedirs(macos_dir, exist_ok=True)
    os.makedirs(res_dir, exist_ok=True)
    os.makedirs(iconset, exist_ok=True)

    sizes = [
        ("icon_16x16.png", 16), ("icon_16x16@2x.png", 32),
        ("icon_32x32.png", 32), ("icon_32x32@2x.png", 64),
        ("icon_128x128.png", 128), ("icon_128x128@2x.png", 256),
        ("icon_256x256.png", 256), ("icon_256x256@2x.png", 512),
        ("icon_512x512.png", 512), ("icon_512x512@2x.png", 1024),
    ]
    for name, sz in sizes:
        subprocess.run(["sips", "-z", str(sz), str(sz), "assets/califfo_icon.png", "--out", os.path.join(iconset, name)], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    subprocess.run(["iconutil", "-c", "icns", iconset, "-o", os.path.join(res_dir, "AppIcon.icns")], check=True)
    shutil.rmtree(iconset, ignore_errors=True)

    shutil.copy2("target/release/r4d-califfo", os.path.join(macos_dir, "CALIFFO"))
    os.chmod(os.path.join(macos_dir, "CALIFFO"), 0o755)
    ver_3 = ".".join(ver.split(".")[:3])
    plist = f"""<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://apple.com">
<plist version="1.0"><dict>
    <key>CFBundleName</key><string>CALIFFO</string>
    <key>CFBundleDisplayName</key><string>CALIFFO</string>
    <key>CFBundleIdentifier</key><string>it.viavattene.califfo</string>
    <key>CFBundleVersion</key><string>{ver}</string>
    <key>CFBundleShortVersionString</key><string>{ver_3}</string>
    <key>CFBundleExecutable</key><string>CALIFFO</string>
    <key>CFBundleIconFile</key><string>AppIcon</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>NSHighResolutionCapable</key><true/>
</dict></plist>
"""
    open(os.path.join(contents, "Info.plist"), "w", encoding="utf-8").write(plist)
    copy_extras([mac_root, res_dir])

    mac_zip = f"dist/CALIFFO-{ver}-macOS.zip"
    run(["ditto", "-c", "-k", "--sequesterRsrc", "--keepParent", mac_root, mac_zip])

    # 2. Pacchetto Windows
    win_root = f"dist/CALIFFO-{ver}-Windows"
    os.makedirs(win_root, exist_ok=True)
    shutil.copy2("target/x86_64-pc-windows-gnu/release/r4d-califfo.exe", os.path.join(win_root, "CALIFFO.exe"))
    copy_extras([win_root])

    win_zip = f"dist/CALIFFO-{ver}-Windows.zip"
    run(["ditto", "-c", "-k", "--keepParent", win_root, win_zip])
    return mac_zip, win_zip

def main():
    dry_run = "--dry-run" in sys.argv
    args = [a for a in sys.argv[1:] if a != "--dry-run"]
    notes = " ".join(args).strip() or "Aggiornamenti, correzioni e miglioramenti."
    old_ver = get_current_version()
    new_ver = bump_version(old_ver)
    print(f"=== RILASCIO AUTOMATICO CALIFFO: {old_ver} -> {new_ver} ===")
    if dry_run:
        print(f"[DRY-RUN] Simulazione completata: nessuna modifica applicata, tag previsto v{new_ver}, note: '{notes}'")
        return

    update_files(old_ver, new_ver)
    run(["git", "add", "Cargo.toml", "README.md", "src/"])
    run(["git", "commit", "-m", f"Release v{new_ver}: {notes}"])
    run(["git", "push"])

    run(["cargo", "build", "--release"])
    run(["cargo", "build", "--release", "--target", "x86_64-pc-windows-gnu"])

    mac_zip, win_zip = build_packages(new_ver)
    run([
        "gh", "release", "create", f"v{new_ver}",
        mac_zip, win_zip,
        "--title", f"CALIFFO {new_ver} (macOS & Windows)",
        "--notes", notes
    ])
    print(f"\n[COMPLETATO] Release v{new_ver} pubblicata su GitHub e disponibile per l'auto-update!")

if __name__ == "__main__":
    main()

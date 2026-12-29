#!/usr/bin/env python3
"""Tentukan apakah perubahan menyentuh kode yang perlu di-build (bukan hanya dokumen).

Daftar berkas yang berubah dibaca dari stdin (keluaran `git diff --name-only`).
Pemakaian:
    git diff --name-only BASE HEAD | python3 scripts/ci/changes.py
    python3 scripts/ci/changes.py --all      # tidak tahu pembandingnya: anggap kode berubah

Menulis `code=true|false` dan `release_build=true|false` ke $GITHUB_OUTPUT.
"""
import os
import sys

CODE_PREFIXES = ("src/", "ui/", "installer/", ".cargo/", ".github/workflows/", "scripts/ci/")
CODE_FILES = {
    "build.rs", "Cargo.toml", "Cargo.lock", "rust-toolchain", "rust-toolchain.toml",
    "clippy.toml", ".clippy.toml", "rustfmt.toml", ".rustfmt.toml",
}

RELEASE_BUILD_PREFIXES = ("installer/", "scripts/ci/", ".github/workflows/")
RELEASE_BUILD_FILES = {"build.rs", "Cargo.toml", "Cargo.lock"}


def is_code(path: str) -> bool:
    return path in CODE_FILES or path.startswith(CODE_PREFIXES)


def is_release_build(path: str) -> bool:
    return path in RELEASE_BUILD_FILES or path.startswith(RELEASE_BUILD_PREFIXES)


def main() -> None:
    if "--all" in sys.argv[1:]:
        files, code, release_build = [], True, True
    else:
        files = [line.strip() for line in sys.stdin if line.strip()]
        code = any(is_code(f) for f in files)
        release_build = any(is_release_build(f) for f in files)
    print(f"berkas berubah: {len(files)}; menyentuh kode: {code}; butuh build rilis/installer: {release_build}")
    for f in files[:30]:
        flags = []
        if is_code(f):
            flags.append("kode")
        if is_release_build(f):
            flags.append("rilis")
        print("  ", f, f"({', '.join(flags)})" if flags else "")
    with open(os.environ.get("GITHUB_OUTPUT") or os.devnull, "a", encoding="utf-8") as out:
        out.write(f"code={'true' if code else 'false'}\n")
        out.write(f"release_build={'true' if release_build else 'false'}\n")


if __name__ == "__main__":
    main()

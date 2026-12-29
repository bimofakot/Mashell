#!/usr/bin/env python3
"""Tulis SATU komentar tetap di PR berisi laporan CI yang gagal.

- Komentar diberi penanda tersembunyi supaya diperbarui, bukan menumpuk.
- Bila CI kemudian hijau, komentar lama diganti pernyataan "hijau" (tidak dibiarkan usang).
- Run yang commit-nya sudah bukan ujung PR dilewati (laporan usang tidak ditulis).
- Isi laporan datang dari artefak `laporan-*` (ditulis report.py), tidak pernah disisipkan ke perintah shell.

Env: GH_TOKEN, REPO, PR, HEAD_SHA, RUN_URL, NEEDS (JSON dari toJSON(needs)).
Folder `laporan/<artefak>/laporan.md` berisi laporan tiap job yang gagal.
"""
import json
import os
import pathlib
import re
import subprocess
import sys

MARK = "<!-- mashell-ci-report -->"
BOT = "github-actions[bot]"
MAX_CHARS = 60000  # batas komentar GitHub 65536


def gh(args: list[str], data: str | None = None) -> str:
    r = subprocess.run(["gh", *args], input=data, capture_output=True, text=True)
    if r.returncode != 0:
        print(f"gh gagal ({' '.join(args[:2])}): {r.stderr.strip()[:300]}", file=sys.stderr)
        sys.exit(1)
    return r.stdout


def main() -> None:
    repo, pr = os.environ["REPO"], os.environ["PR"]
    head, run_url = os.environ["HEAD_SHA"], os.environ["RUN_URL"]
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", repo) or not pr.isdigit() or not re.fullmatch(r"[0-9a-f]{40}", head):
        sys.exit("masukan tidak valid")

    live = gh(["api", f"repos/{repo}/pulls/{pr}", "--jq", ".head.sha"]).strip()
    if live != head:
        print(f"run ini usang (ujung PR {live[:7]}, run {head[:7]}), dilewati")
        return

    needs = json.loads(os.environ.get("NEEDS") or "{}")
    bad = sorted(k for k, v in needs.items() if v.get("result") not in ("success", "skipped"))
    reports = sorted(pathlib.Path("laporan").glob("*/laporan.md"))

    ids = gh([
        "api", "--paginate", f"repos/{repo}/issues/{pr}/comments", "--jq",
        f'.[] | select(.user.login=="{BOT}") | select(.body|startswith("{MARK}")) | .id',
    ]).split()

    short = head[:7]
    status_lines = [
        f"- `{name}`: `{info.get('result', 'unknown')}`"
        for name, info in sorted(needs.items())
    ]
    if bad or reports:
        parts = [
            MARK,
            f"# CI merah di PR #{pr}",
            "",
            f"Commit ujung PR: `{short}` | Run: {run_url}",
            "Komentar ini diperbarui otomatis tiap push dan hanya berlaku untuk commit di atas.",
        ]
        if status_lines:
            parts += ["", "Ringkasan job:", *status_lines]
        for p in reports:
            parts += ["", p.read_text("utf-8").strip()]
        if not reports:
            parts += ["", f"Job gagal tanpa laporan: {', '.join(bad)}. Buka run di atas."]
        body = "\n".join(parts)
        if len(body) > MAX_CHARS:
            body = body[:MAX_CHARS] + "\n\n... (dipotong, buka run di atas)"
    else:
        parts = [
            MARK,
            f"# CI hijau di PR #{pr}",
            "",
            f"Commit ujung PR: `{short}` | Run: {run_url}",
            "Semua pemeriksaan lulus dan siap di-review / merge.",
        ]
        if status_lines:
            parts += ["", "Ringkasan job:", *status_lines]
        body = "\n".join(parts)

    payload = json.dumps({"body": body})
    if ids:
        gh(["api", "-X", "PATCH", f"repos/{repo}/issues/comments/{ids[-1]}", "--input", "-"], payload)
    else:
        gh(["api", "-X", "POST", f"repos/{repo}/issues/{pr}/comments", "--input", "-"], payload)
    print("komentar PR diperbarui" if ids else "komentar PR dibuat")


if __name__ == "__main__":
    main()

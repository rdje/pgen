# Artifact cleanup record (§8 of the session directive — overwrite-only, latest entry only)

Last census: **2026-11-20 09:40** — the pass after svpp 1.0.25's commit (PGEN-OPS-MEMSAFE-0041): 25 stray entries removed (0 MB), the one-day Cargo sweep freed 1,425 MB over its 42 profile directories, rust/target 228,842 MB after; nothing cited touched

How to read this file: a fresh session runs `python3 scripts/artifact_cleanup.py census`, which reads the date above and prints `due=yes` when it is older than 24 hours; the pass is then `apply --stray`, `sweep` after the day's chain, and `record --summary`, which rewrites this file (TOOLBOX.md, quick chooser; leaf OPS-MEMSAFE.11). The classes and the KEEP rules are in docs/decisions/feedback_disk_hygiene_proactive.md.

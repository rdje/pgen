# Artifact cleanup record (§8 of the session directive — overwrite-only, latest entry only)

Last census: **2026-11-21 17:30** — the pass after svpp 1.0.27's commit (PGEN-SV-CORPUS-GRAD-0534): 6 stray entries removed (0 MB), the one-day Cargo sweep freed 2,406 MB over its 44 profile directories (205,060 -> 202,654 MB in its reach); nothing cited touched; the keep file names rust/target/svpp_1027r (the next svpp release's --previous) and the verified copy under rust/target/svpp_1025r

How to read this file: a fresh session runs `python3 scripts/artifact_cleanup.py census`, which reads the date above and prints `due=yes` when it is older than 24 hours; the pass is then `apply --stray`, `sweep` after the day's chain, and `record --summary`, which rewrites this file (TOOLBOX.md, quick chooser; leaf OPS-MEMSAFE.11). The classes and the KEEP rules are in docs/decisions/feedback_disk_hygiene_proactive.md.

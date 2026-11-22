# Artifact cleanup record (§8 of the session directive — overwrite-only, latest entry only)

Last census: **2026-11-22 20:11** — the pass after the white-space release's commit (PGEN-SV-CORPUS-GRAD-0536, SystemVerilog 1.0.254, VHDL 1.0.9, svpp 1.0.28): no stray entry (0 removed), the one-day Cargo sweep freed 6,080 MB over its 45 profile directories (214,938 -> 208,858 MB in its reach); nothing cited touched; the keep file names rust/target/eus129r (the next svpp release's --previous) and the verified copy under rust/target/svpp_1025r

How to read this file: a fresh session runs `python3 scripts/artifact_cleanup.py census`, which reads the date above and prints `due=yes` when it is older than 24 hours; the pass is then `apply --stray`, `sweep` after the day's chain, and `record --summary`, which rewrites this file (TOOLBOX.md, quick chooser; leaf OPS-MEMSAFE.11). The classes and the KEEP rules are in docs/decisions/feedback_disk_hygiene_proactive.md.

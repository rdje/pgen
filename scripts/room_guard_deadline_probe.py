#!/usr/bin/env python3
"""scripts/room_guard_deadline_probe.py — the room guard fits a window that has an end.

OPS-MEMSAFE.14 (2026-12-14). On the shared host a workload runs in a window the host coordinator grants, and the
window has an end. `scripts/run_with_room_guard.sh` waited for room without a bound and ran a stopped step again up to
three times, so a step could start late, with a timeout computed earlier, and pass the end. With
`ROOM_DEADLINE_EPOCH` (epoch seconds) it stops waiting and starts nothing once fewer than `ROOM_MIN_STEP_S` seconds are
left (exit 92, halt marker), and it caps the guard's `--timeout-s` at the seconds left. This probe shows it on the
real wrapper and the real guard, with `bash` and `sleep` only.

  NO-DEADLINE-UNCHANGED         no deadline: the child's exit code passes through, no timeout is added
  DEADLINE-CAPS-A-TIMEOUT       a 600 s timeout with 8 s left: the guard is given at most 8 s and stops the job, exit 99
  DEADLINE-ADDS-A-TIMEOUT       no timeout with 8 s left: the guard is given at most 8 s, exit 99
  DEADLINE-KEEPS-A-SHORTER-ONE  a 3 s timeout with 100 s left: the guard keeps 3 s, exit 99
  DEADLINE-REFUSES-A-LATE-START 5 s left, 60 s needed: exit 92, the job is not started, the halt marker is written
  DEADLINE-ENDS-THE-WAIT        waiting for room (a level the host cannot meet) with 70 s left: the wait ends at the next
                                look, exit 92, the job is not started
  DEADLINE-BAD-VALUE            a deadline that is not a number: exit 2, the job is not started

USAGE   python3 scripts/room_guard_deadline_probe.py        (about a minute; no compile, no network)
EXIT    0 every arm as expected, 1 otherwise. The last line is ROOM-GUARD-DEADLINE: PASS arms=7 or ...: FAIL.
Each call runs in a session of its own and the probe removes that session's processes afterwards, also when an arm
fails. NOT INSIDE A GRANTED WORKLOAD, for that reason.
Its markers and logs go to rust/target/generated_logs/room_guard_deadline_probe/ (ignored).
"""
import os
import re
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(os.environ.get("PGEN_ROOM_PROBE_ROOT") or Path(__file__).resolve().parents[1])
OUT = ROOT / "rust/target/generated_logs/room_guard_deadline_probe"
QUIET = ("--budget-mb 512 --interval-s 1 --used-launch-pct 0 --used-stop-pct 0 --floor-pct 0 --disk-floor-gb 0 "
         "--fseventsd-limit-mb 0 --swapout-floor 0").split()
results = []


def record(arm, ok, detail):
    results.append(bool(ok))
    print("ROOM-GUARD-DEADLINE: %-29s %s  %s" % (arm, "ok  " if ok else "FAIL", detail))


def run(name, guard_args, command, env_extra, limit=90):
    """One call of the wrapper. Returns (exit code or None, seconds, output, started?, halted?)."""
    started, halt = OUT / (name + ".started"), OUT / (name + ".halt")
    for f in (started, halt):
        f.unlink(missing_ok=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("ROOM_", "PGEN_GUARD_"))}
    env.update(ROOM_PCT="100", ROOM_HALT_MARKER=str(halt), PGEN_TRACE_VERBOSITY="low")
    env.update(env_extra)
    argv = (["bash", str(ROOT / "scripts/run_with_room_guard.sh")] + QUIET + ["--marker", str(OUT / (name + ".marker"))]
            + guard_args + ["--", "bash", "-c", "touch '%s'; %s" % (started, command)])
    log = OUT / (name + ".log")
    t0 = time.time()
    # A session of its own, so that a call that does not return in time is removed whole: the wrapper, the guard and
    # the job, which the guard puts in another process group of the same session.
    with open(log, "w") as sink:
        call = subprocess.Popen(argv, stdout=sink, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL, env=env,
                                cwd=str(ROOT), start_new_session=True)
        try:
            code = call.wait(timeout=limit)
        except subprocess.TimeoutExpired:
            code = None
        secs = time.time() - t0
        sweep(call.pid)
        call.wait()
    return code, secs, log.read_text(errors="replace"), started.exists(), halt.exists()


def sweep(sid):
    """Kill every live process whose session is `sid`."""
    for _ in range(5):
        out = subprocess.run(["ps", "-axo", "pid=,stat="], capture_output=True, text=True).stdout
        found = []
        for line in out.split("\n"):
            parts = line.split()
            if len(parts) < 2 or parts[1].startswith("Z"):
                continue
            try:
                if os.getsid(int(parts[0])) == sid:
                    found.append(int(parts[0]))
            except (ProcessLookupError, PermissionError):
                pass
        if not found:
            return
        for pid in found:
            try:
                os.kill(pid, signal.SIGKILL)
            except (ProcessLookupError, PermissionError):
                pass
        time.sleep(0.2)


def given_timeout(text):
    found = re.findall(r"memory-guard: started .*? timeout=(\d+)s", text)
    return int(found[0]) if found else None


def main():
    if not (ROOT / "scripts/run_with_room_guard.sh").is_file():
        print("ROOM-GUARD-DEADLINE: FAIL: no wrapper under", ROOT)
        return 1
    OUT.mkdir(parents=True, exist_ok=True)
    now = lambda: int(time.time())

    code, secs, text, started, _ = run("no_deadline", ["--timeout-s", "0"], "exit 7", {})
    record("NO-DEADLINE-UNCHANGED", code == 7 and started and given_timeout(text) == 0,
           "exit %s, job started: %s, timeout given to the guard: %s s" % (code, started, given_timeout(text)))

    code, secs, text, started, _ = run("caps", ["--timeout-s", "600"], "sleep 300",
                                       {"ROOM_DEADLINE_EPOCH": str(now() + 8), "ROOM_MIN_STEP_S": "2"})
    given = given_timeout(text)
    record("DEADLINE-CAPS-A-TIMEOUT", code == 99 and started and given is not None and 1 <= given <= 8 and secs < 40,
           "exit %s after %.0f s, timeout given to the guard: %s s" % (code, secs, given))

    code, secs, text, started, _ = run("adds", [], "sleep 300",
                                       {"ROOM_DEADLINE_EPOCH": str(now() + 8), "ROOM_MIN_STEP_S": "2"})
    given = given_timeout(text)
    record("DEADLINE-ADDS-A-TIMEOUT", code == 99 and started and given is not None and 1 <= given <= 8 and secs < 40,
           "exit %s after %.0f s, timeout given to the guard: %s s" % (code, secs, given))

    code, secs, text, started, _ = run("keeps", ["--timeout-s", "3"], "sleep 300",
                                       {"ROOM_DEADLINE_EPOCH": str(now() + 100), "ROOM_MIN_STEP_S": "2"})
    record("DEADLINE-KEEPS-A-SHORTER-ONE", code == 99 and started and given_timeout(text) == 3,
           "exit %s after %.0f s, timeout given to the guard: %s s" % (code, secs, given_timeout(text)))

    code, secs, text, started, halted = run("late", ["--timeout-s", "600"], "sleep 300",
                                            {"ROOM_DEADLINE_EPOCH": str(now() + 5)}, limit=20)
    record("DEADLINE-REFUSES-A-LATE-START", code == 92 and not started and halted,
           "exit %s after %.0f s, job started: %s, halt marker: %s" % (code, secs, started, halted))

    code, secs, text, started, halted = run("wait", ["--timeout-s", "600"], "sleep 300",
                                            {"ROOM_PCT": "0", "ROOM_DEADLINE_EPOCH": str(now() + 70), "ROOM_MIN_STEP_S": "60"},
                                            limit=80)
    record("DEADLINE-ENDS-THE-WAIT", code == 92 and not started and halted and 20 <= secs <= 60,
           "exit %s after %.0f s of waiting for room, job started: %s, halt marker: %s" % (code, secs, started, halted))

    code, secs, text, started, _ = run("bad", ["--timeout-s", "600"], "sleep 300", {"ROOM_DEADLINE_EPOCH": "soon"}, limit=20)
    record("DEADLINE-BAD-VALUE", code == 2 and not started, "exit %s, job started: %s" % (code, started))

    ok = all(results) and len(results) == 7
    print("ROOM-GUARD-DEADLINE: %s arms=%d" % ("PASS" if ok else "FAIL", len(results)))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())

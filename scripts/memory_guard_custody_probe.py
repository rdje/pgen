#!/usr/bin/env python3
"""scripts/memory_guard_custody_probe.py — who can stop a job that the memory guard runs.

OPS-MEMSAFE.14 (2026-12-14). On the shared host a build starts through the host coordinator's launcher. That launcher
owns ONE process group, the one its child leads: at the end of the window it kills that group (TERM, then KILL, no
grace), and it reports the workload gone when that group is empty. `scripts/run_with_memory_guard.sh` starts its job in a
process group of its own by default, so that the guard can stop the whole tree with one group kill. Under the launcher
that default puts the compile outside the launcher's reach. `--same-group` (or `PGEN_GUARD_SAME_GROUP=1`) keeps the job
in the caller's group. This probe shows both on the real guard, with `bash` and `sleep` processes only.

Each arm starts a supervisor the way the launcher starts its child (a new session, so the supervisor leads a new
group), lets it run the guard on a small tree (a shell, a sub-shell, two sleeps), and reads the processes of that
session from the system.

  DEFAULT-OWN-GROUP          default mode: the job leads a group of its own
  DEFAULT-GROUP-KILL-MISSES  default mode: a KILL of the supervisor's group leaves the job's tree running (the gap; the
                             probe then removes what is left)
  DEFAULT-GUARD-TIMEOUT      default mode: the guard's timeout stops the whole tree, exit 99 (unchanged behaviour)
  SAME-GROUP-MEMBERSHIP      --same-group: every process of the session is in the supervisor's group
  SAME-GROUP-GROUP-KILL      --same-group: the launcher's stop (TERM, then KILL) leaves nothing of the session
  SAME-GROUP-GUARD-TIMEOUT   --same-group: the guard's timeout stops the tree by pid, exit 99, and the supervisor, which
                             shares the group, is not signalled
  SAME-GROUP-BY-ENVIRONMENT  PGEN_GUARD_SAME_GROUP=1 through scripts/run_with_room_guard.sh: same membership, same stop

USAGE   python3 scripts/memory_guard_custody_probe.py        (about 40 s; no compile, no network)
EXIT    0 every arm as expected, 1 otherwise. The last line is MEMORY-GUARD-CUSTODY: PASS arms=7 or ...: FAIL.
NOT INSIDE A GRANTED WORKLOAD: the probe creates sessions of its own, which is what a supervised job must not do.
Its markers and logs go to rust/target/generated_logs/memory_guard_custody_probe/ (ignored).
"""
import os
import re
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(os.environ.get("PGEN_CUSTODY_PROBE_ROOT") or Path(__file__).resolve().parents[1])
OUT = ROOT / "rust/target/generated_logs/memory_guard_custody_probe"
QUIET = ("--budget-mb 512 --interval-s 1 --used-launch-pct 0 --used-stop-pct 0 --floor-pct 0 --disk-floor-gb 0 "
         "--fseventsd-limit-mb 0 --swapout-floor 0")
JOB = "(sleep 300 & wait) & sleep 300 & wait"
results = []


def session_pids(sid):
    """Every live process whose session is `sid`, whatever its group or parent."""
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
    return found


def sleepers(sid):
    out = []
    for pid in session_pids(sid):
        cmd = subprocess.run(["ps", "-o", "command=", "-p", str(pid)], capture_output=True, text=True).stdout.strip()
        if cmd == "sleep 300":
            out.append(pid)
    return out


def wait_for(test, seconds=12.0):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        value = test()
        if value:
            return value
        time.sleep(0.1)
    return test()


def start(name, guard_args, *, wrapper="scripts/run_with_memory_guard.sh", env_extra=None):
    OUT.mkdir(parents=True, exist_ok=True)
    log = OUT / (name + ".log")
    marker = OUT / (name + ".marker")
    for path in (log, marker):
        if path.exists():
            path.unlink()
    command = ("bash %s %s %s --marker %s -- bash -c '%s'; echo GUARD-RC=$?; echo SUPERVISOR-ALIVE-AFTER"
               % (wrapper, QUIET, guard_args, marker, JOB))
    env = dict(os.environ)
    env.pop("PGEN_GUARD_SAME_GROUP", None)
    env["PGEN_TRACE_VERBOSITY"] = "low"
    env["ROOM_PCT"] = "100"
    env.update(env_extra or {})
    handle = open(log, "w")
    leader = subprocess.Popen(["bash", "-c", command], cwd=ROOT, env=env, start_new_session=True,
                              stdin=subprocess.DEVNULL, stdout=handle, stderr=subprocess.STDOUT)
    handle.close()
    return leader, log


def started_line(log):
    found = re.search(r"started pid=(\d+) pgid=(\d+)", log.read_text(errors="replace"))
    return (int(found.group(1)), int(found.group(2))) if found else None


def sweep(sid):
    for pid in session_pids(sid):
        try:
            os.kill(pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            pass


def record(arm, ok, detail):
    results.append(ok)
    print("MEMORY-GUARD-CUSTODY: %-26s %s  %s" % (arm, "ok  " if ok else "FAIL", detail), flush=True)


def group_kill(leader, *, term_first):
    try:
        if term_first:
            os.killpg(leader.pid, signal.SIGTERM)
        os.killpg(leader.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    leader.wait(timeout=5)
    time.sleep(1.5)
    return session_pids(leader.pid)


def arm_default():
    leader, log = start("default_group_kill", "--timeout-s 0")
    try:
        up = wait_for(lambda: len(sleepers(leader.pid)) == 2 and started_line(log))
        if not up:
            record("DEFAULT-OWN-GROUP", False, "the tree did not come up: " + log.read_text(errors="replace")[-200:])
            record("DEFAULT-GROUP-KILL-MISSES", False, "not run")
            return
        job, printed = started_line(log)
        own = os.getpgid(job) == job == printed and job != leader.pid
        record("DEFAULT-OWN-GROUP", own, "the job leads group %d; the supervisor's group is %d" % (os.getpgid(job), leader.pid))
        left = group_kill(leader, term_first=False)
        alive = [pid for pid in left if os.getpgid(pid) == job]
        record("DEFAULT-GROUP-KILL-MISSES", len(alive) >= 3,
               "%d processes of the job's group outlived the kill of the supervisor's group" % len(alive))
    finally:
        sweep(leader.pid)
    gone = wait_for(lambda: not session_pids(leader.pid), 5)
    if not gone:
        record("DEFAULT-GROUP-KILL-MISSES", False, "the probe could not remove what was left")


def arm_timeout(arm, name, guard_args):
    leader, log = start(name, guard_args + " --timeout-s 3")
    try:
        try:
            leader.wait(timeout=30)
        except subprocess.TimeoutExpired:
            record(arm, False, "the supervisor did not return in 30 s")
            return
        text = log.read_text(errors="replace")
        time.sleep(0.5)
        left = session_pids(leader.pid)
        ok = "GUARD-RC=99" in text and "SUPERVISOR-ALIVE-AFTER" in text and not left
        record(arm, ok, "guard exit %s, supervisor went on: %s, processes left: %d" % (
            (re.findall(r"GUARD-RC=(\d+)", text) or ["?"])[0], "SUPERVISOR-ALIVE-AFTER" in text, len(left)))
    finally:
        sweep(leader.pid)


def arm_same_group(arm_members, arm_kill, name, guard_args, **kwargs):
    leader, log = start(name, guard_args + " --timeout-s 0", **kwargs)
    try:
        up = wait_for(lambda: len(sleepers(leader.pid)) == 2 and started_line(log))
        if not up:
            if arm_members:
                record(arm_members, False, "the tree did not come up: " + log.read_text(errors="replace")[-200:])
            record(arm_kill, False, "not run")
            return
        members = session_pids(leader.pid)
        outside = [pid for pid in members if os.getpgid(pid) != leader.pid]
        _, printed = started_line(log)
        inside = not outside and printed == leader.pid and len(members) >= 5
        if arm_members:
            record(arm_members, inside, "%d processes in the session, %d outside the supervisor's group %d" % (
                len(members), len(outside), leader.pid))
        left = group_kill(leader, term_first=True)
        record(arm_kill, inside and not left, "%d processes in the session before the stop, %d after, %d outside the group" % (
            len(members), len(left), len(outside)))
    finally:
        sweep(leader.pid)


def main():
    if not (ROOT / "scripts/run_with_memory_guard.sh").is_file():
        print("MEMORY-GUARD-CUSTODY: FAIL: no guard under", ROOT)
        return 1
    arm_default()
    arm_timeout("DEFAULT-GUARD-TIMEOUT", "default_timeout", "")
    arm_same_group("SAME-GROUP-MEMBERSHIP", "SAME-GROUP-GROUP-KILL", "same_group_kill", "--same-group")
    arm_timeout("SAME-GROUP-GUARD-TIMEOUT", "same_group_timeout", "--same-group")
    arm_same_group(None, "SAME-GROUP-BY-ENVIRONMENT", "same_group_env", "", wrapper="scripts/run_with_room_guard.sh",
                   env_extra={"PGEN_GUARD_SAME_GROUP": "1"})
    ok = all(results) and len(results) == 7
    print("MEMORY-GUARD-CUSTODY: %s arms=%d" % ("PASS" if ok else "FAIL", len(results)))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())

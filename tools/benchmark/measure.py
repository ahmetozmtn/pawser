"""İzole KWin ve isteğe bağlı Pawser sürecinin CPU ve PSS ölçümü."""
from bisect import bisect_right
from contextlib import ExitStack
import json
import os
import re
from statistics import median, quantiles
from pathlib import Path
import subprocess
import sys
import time


def sample(pid):
    root = Path(f"/proc/{pid}")
    fields = (root / "stat").read_text().split(") ")[1].split()
    cpu = (int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK")
    try:
        memory = (root / "smaps_rollup").read_text()
        metric = "Pss:"
    except PermissionError:
        memory = (root / "status").read_text()
        metric = "VmRSS:"
    kib = next(int(line.split()[1]) for line in memory.splitlines() if line.startswith(metric))
    return cpu, kib, metric


def measure(pids, moving):
    start = time.monotonic()
    initial = {name: sample(pid)[0] for name, pid in pids.items()}
    peak = dict.fromkeys(pids, 0)
    if moving:
        motion = subprocess.Popen([str(Path.home() / "motion")])
    for second in range(1, 61):
        time.sleep(max(0, start + second - time.monotonic()))
        for name, pid in pids.items():
            _, kib, _ = sample(pid)
            peak[name] = max(peak[name], kib)
    elapsed = time.monotonic() - start
    if moving and motion.wait() != 0:
        raise RuntimeError("motion failed")
    for name, pid in pids.items():
        cpu, _, metric = sample(pid)
        used = (cpu - initial[name]) * 100 / elapsed
        print(json.dumps(dict(run=run, moving=moving, process=name, cpu=round(used, 4),
                              metric=metric, peak_kib=peak[name])), flush=True)


def trace_commits(log):
    # Only the isolated synthetic session has protocol logging enabled.
    sent = subprocess.check_output([str(Path.home() / "motion")], text=True)
    times = [int(t) for t in sent.splitlines()]
    time.sleep(0.2)
    latencies = []
    # wayland-backend prints UNIX microseconds modulo 2**32 in milliseconds.
    # Match the first commit for each distinct movement, skipping animation-only commits.
    next_index = 0
    margin = None
    for line in log.read_text().splitlines():
        move = re.search(r"set_margin\(249, 0, 0, (\d+)\)", line)
        if move:
            margin = int(move[1])
        if margin is None or ".commit()" not in line:
            continue
        timestamp = round(float(line.split("]")[0].lstrip("[")) * 1000)
        commit = times[0] + ((timestamp - times[0]) % 2**32)
        if commit <= times[-1] + 200_000:
            for i in range(bisect_right(times, commit) - 1, next_index - 1, -1):
                x = 100 + abs(i % 120 - 60) * 10
                if margin == x - 72:
                    latencies.append((commit - times[i]) / 1000)
                    next_index = i + 1
                    break
        margin = None
    print(json.dumps(dict(matched=len(latencies), samples=len(times),
                          median_ms=median(latencies),
                          p95_ms=quantiles(latencies, n=100, method="inclusive")[94])))


if os.environ["WAYLAND_DISPLAY"] != "paw-test" or os.environ["XDG_RUNTIME_DIR"] != os.environ["HOME"]:
    raise SystemExit(1)


def stop(process):
    process.terminate()
    process.wait(timeout=5)


with ExitStack() as cleanup:
    kwin = subprocess.Popen(["kwin_wayland", "--virtual", "--no-lockscreen", "--width", "800",
                             "--height", "600", "--socket", "paw-test"], stderr=subprocess.DEVNULL)
    cleanup.callback(stop, kwin)
    subprocess.run(["gdbus", "wait", "--session", "--timeout", "5", "org.kde.KWin"], check=True)
    pids = {"kwin": kwin.pid}
    if os.environ["MODE"] in ("pawser", "trace"):
        locker = subprocess.Popen(["python3", "tools/lock-fixture.py"])
        cleanup.callback(stop, locker)
        subprocess.run(["gdbus", "wait", "--session", "--timeout", "5", "org.freedesktop.ScreenSaver"], check=True)
        env = os.environ.copy()
        stderr = None
        if env["MODE"] == "trace":
            env["WAYLAND_DEBUG"] = "1"
            log = Path.home() / "protocol"
            stderr = cleanup.enter_context(log.open("w"))
        daemon = subprocess.Popen(["target/release/pawser-daemon"], env=env, stderr=stderr)
        cleanup.callback(stop, daemon)
        pids["pawser"] = daemon.pid
        for _ in range(100):
            if daemon.poll() is not None:
                raise RuntimeError("Pawser did not start")
            state = subprocess.run(["target/release/pawser-daemon", "status"], capture_output=True)
            if state.stdout.strip() == b"Pawser is running.":
                break
            time.sleep(0.1)
        else:
            raise RuntimeError("No pointer source")
    time.sleep(1)
    for key, pid in pids.items():
        print(key, sample(pid), file=sys.stderr, flush=True)
    if os.environ["MODE"] == "trace":
        time.sleep(30)
        trace_commits(log)
        sys.exit(0)
    for run in range(1, 4):
        time.sleep(30)
        measure(pids, False)
        measure(pids, True)

import subprocess


def _run(cmd: str, check: bool = False, cwd: str | None = None) -> int:
    print(f"$ {cmd}")
    proc = subprocess.run(
        cmd,
        shell=True,
        cwd=cwd,
        text=True,
        capture_output=True,
    )
    if proc.stdout:
        print(proc.stdout.rstrip())
    if proc.stderr:
        print(proc.stderr.rstrip())
    if check and proc.returncode != 0:
        raise RuntimeError(f"command failed with exit code {proc.returncode}")
    return proc.returncode


def tmux_boot(session: str = "scenario") -> int:
    return _run(
        f"tmux has-session -t {session} 2>/dev/null || tmux new-session -d -s {session} -n shell",
        check=True,
    )


def tmux_send(cmd: str, session: str = "scenario", pane: str = "shell") -> int:
    escaped = cmd.replace("'", "'\"'\"'")
    return _run(f"tmux send-keys -t {session}:{pane} '{escaped}' C-m", check=True)


def tmux_read(session: str = "scenario", pane: str = "shell", lines: int = 80) -> int:
    return _run(f"tmux capture-pane -t {session}:{pane} -p -S -{lines}", check=True)


def tmux_key(key: str, session: str = "scenario", pane: str = "shell") -> int:
    return _run(f"tmux send-keys -t {session}:{pane} {key}", check=True)


def playwright_repl_start(session: str = "scenario", pane: str = "shell") -> int:
    return tmux_send("DISPLAY=:99 playwright-repl --headed", session=session, pane=pane)


def playwright(command: str, session: str = "scenario", pane: str = "shell") -> int:
    return tmux_send(command, session=session, pane=pane)

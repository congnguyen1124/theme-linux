#!/usr/bin/env python3
"""Regression tests for the wrapper's environment cleanup and exit status.

The wrapper runs with a private HOME, an otherwise empty environment, and a PATH
containing only command doubles plus grep. Systemd, D-Bus and niri are never run.
"""

import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import textwrap


PROJECT = Path(__file__).resolve().parents[2]
LAUNCHER = PROJECT / "packaging/session/cn-desktop-session"
MOCK = r'''
import json
import os
from pathlib import Path
import sys

root = Path(os.environ["CN_TEST_STATE"])
state_file = root / "state.json"
state = json.loads(state_file.read_text())
name = Path(sys.argv[0]).name
args = sys.argv[1:]
with (root / "calls.jsonl").open("a") as handle:
    handle.write(json.dumps({"command": name, "args": args}) + "\n")

def save():
    state_file.write_text(json.dumps(state))

def fail():
    print("Unexpected mock command:", name, args, file=sys.stderr)
    sys.exit(98)

if name == "niri":
    if args != ["validate", "--config", os.environ["NIRI_CONFIG"]]:
        fail()
    sys.exit(0)
if name in ("cn-shell", "cn-files"):
    fail()  # Presence is checked, but neither application should run here.
if name == "niri-session":
    if args:
        fail()
    mode = os.environ["CN_TEST_MODE"]
    if mode == "reject-after-check":
        sys.exit(1)
    if mode == "fail-before-import":
        sys.exit(7)
    if mode == "already-active":
        fail()
    for key in ("NIRI_CONFIG", "CN_DESKTOP_ENV_OWNER"):
        state["manager"][key] = os.environ[key]
        state["dbus"][key] = os.environ[key]
    save()
    sys.exit(9 if mode == "fail-after-import" else 0)
if name == "systemctl":
    if args == ["--user", "-q", "is-active", "niri.service"]:
        sys.exit(0 if state["active"] else 3)
    if args == ["--user", "show-environment"]:
        for key, value in state["manager"].items():
            print(key + "=" + value)
        sys.exit(0)
    if len(args) == 3 and args[:2] == ["--user", "set-environment"]:
        key, value = args[2].split("=", 1)
        state["manager"][key] = value
        save()
        sys.exit(0)
    if len(args) == 3 and args[:2] == ["--user", "unset-environment"]:
        key, separator, expected = args[2].partition("=")
        if not separator or state["manager"].get(key) == expected:
            state["manager"].pop(key, None)
        save()
        sys.exit(0)
    fail()
if name == "dbus-update-activation-environment":
    for item in args:
        key, separator, value = item.partition("=")
        if not separator or key not in ("NIRI_CONFIG", "CN_DESKTOP_ENV_OWNER"):
            fail()
        state["dbus"][key] = value
    save()
    sys.exit(0)
fail()
'''


def require(condition, message, result):
    if not condition:
        raise AssertionError(
            message + "\nstdout:\n" + result.stdout + "\nstderr:\n" + result.stderr
        )


def run_case(base, label, mode, expected_status, original=None):
    root = base / label
    binary_dir = root / "bin"
    fixture_home = root / "home"
    fixture_home.mkdir(parents=True)
    binary_dir.mkdir()
    config_dir = fixture_home / ".config/cn-desktop"
    config_dir.mkdir(parents=True)
    (config_dir / "niri.kdl").write_text("// Test fixture, never read by niri.\n")

    # An absolute interpreter path avoids depending on a real executable in PATH.
    for name in (
        "niri", "niri-session", "cn-shell", "cn-files", "systemctl",
        "dbus-update-activation-environment",
    ):
        command = binary_dir / name
        command.write_text("#!" + sys.executable + "\n" + textwrap.dedent(MOCK))
        command.chmod(0o700)
    (binary_dir / "grep").symlink_to(GREP)

    expected_manager = {"UNRELATED_VALUE": "preserve this exactly"}
    if original is not None:
        expected_manager["NIRI_CONFIG"] = original
    before = {
        "manager": dict(expected_manager),
        "dbus": dict(expected_manager),
        "active": mode == "already-active",
    }
    (root / "state.json").write_text(json.dumps(before))
    environment = {
        "HOME": str(fixture_home),
        "PATH": str(binary_dir),
        "CN_TEST_STATE": str(root),
        "CN_TEST_MODE": mode,
        "LC_ALL": "C",
    }
    if original is not None:
        environment["NIRI_CONFIG"] = original

    result = subprocess.run(
        [BASH, "--noprofile", "--norc", str(LAUNCHER)],
        env=environment, text=True, capture_output=True, timeout=10, check=False,
    )
    after = json.loads((root / "state.json").read_text())
    calls = [json.loads(line) for line in (root / "calls.jsonl").read_text().splitlines()]
    require(result.returncode == expected_status,
            f"{label}: exit {result.returncode}, expected {expected_status}", result)
    require(after["manager"] == expected_manager,
            f"{label}: manager environment changed unexpectedly: {after['manager']}", result)

    mutations = [call for call in calls if (
        call["command"] == "dbus-update-activation-environment"
        or (call["command"] == "systemctl" and len(call["args"]) > 1
            and call["args"][1] in ("set-environment", "unset-environment"))
    )]
    if mode in ("already-active", "reject-after-check", "fail-before-import"):
        require(not mutations, f"{label}: mutated environment before import", result)
        require(after == before, f"{label}: changed pre-existing session state", result)
    else:
        require(len(mutations) == 3, f"{label}: cleanup did not complete", result)
        expected_dbus = dict(expected_manager)
        expected_dbus["NIRI_CONFIG"] = original if original is not None else ""
        expected_dbus["CN_DESKTOP_ENV_OWNER"] = ""
        require(after["dbus"] == expected_dbus,
                f"{label}: D-Bus configuration was not restored", result)
    if mode == "already-active":
        require(not any(call["command"] == "niri-session" for call in calls),
                f"{label}: invoked upstream session despite active service", result)
    print("PASS " + label)


if __name__ == "__main__":
    if os.geteuid() == 0:
        sys.exit("Run these tests as a regular user; the real launcher rejects root.")
    BASH = shutil.which("bash")
    GREP = shutil.which("grep")
    if not BASH or not GREP:
        sys.exit("These tests require bash and grep.")
    with tempfile.TemporaryDirectory(prefix="cn-session-tests-") as directory:
        base = Path(directory)
        run_case(base, "clear-new-override", "normal", 0)
        run_case(base, "restore-inherited-override", "normal", 0,
                 original="/previous configuration/niri.kdl")
        run_case(base, "reject-already-active", "already-active", 1)
        run_case(base, "reject-after-preflight", "reject-after-check", 1)
        run_case(base, "preserve-early-failure", "fail-before-import", 7)
        run_case(base, "cleanup-and-preserve-late-failure", "fail-after-import", 9)
    print("6 isolated session lifecycle tests passed.")

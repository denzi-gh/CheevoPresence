"""Move a real 1.5 install to 2.0 the way 1.5 updates itself.

Usage: move_from_1_5.py <1.5 release asset> <2.0 release asset>
"""

import os
import plistlib
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

WINDOWS = os.name == "nt"
if WINDOWS:
    import winreg

    from desktop.platform import windows as old_app
else:
    from desktop.platform import macos as old_app

RUN_KEY = r"Software\Microsoft\Windows\CurrentVersion\Run"
WINDOWS_APP = Path(os.environ.get("LOCALAPPDATA", ""), "CheevoPresence", "CheevoPresence.exe")
MAC_APP = Path.home() / "Applications" / "CheevoPresence.app"


def install_old(asset):
    if WINDOWS:
        exe = Path(tempfile.mkdtemp(prefix="cheevo-1.5-")) / "CheevoPresence.exe"
        shutil.copy2(asset, exe)
        return exe
    is_running = ["pgrep", "-f", str(MAC_APP)]
    wait_for("no other app is running", lambda: subprocess.run(is_running, check=False).returncode)
    MAC_APP.parent.mkdir(exist_ok=True)
    shutil.rmtree(MAC_APP, ignore_errors=True)
    subprocess.run(["ditto", "-x", "-k", asset, MAC_APP.parent], check=True)
    return MAC_APP / "Contents" / "MacOS" / "CheevoPresence"


def start_with_the_system():
    if WINDOWS:
        assert old_app.set_autostart(True) is None
    else:
        payload = old_app._build_launch_agent_payload(old_app._get_launch_command())
        old_app._write_launch_agent(old_app.get_launch_agent_path(), payload)


def autostart_command():
    if WINDOWS:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, RUN_KEY) as key:
            return winreg.QueryValueEx(key, "CheevoPresence")[0]
    with open(old_app.get_launch_agent_path(), "rb") as file:
        return " ".join(plistlib.load(file)["ProgramArguments"])


def ended_process():
    process = subprocess.Popen([sys.executable, "-c", ""])
    process.wait()
    return process.pid


def update(asset, old_pid):
    download = Path(tempfile.mkdtemp(prefix="CheevoPresence-download-")) / Path(asset).name
    shutil.copy2(asset, download)
    silent = ["/S"] if WINDOWS else []
    error = old_app.stage_update_install(str(download), silent, old_pid)
    assert error is None, error


def wait_for(what, done, seconds=120):
    end = time.monotonic() + seconds
    while not done():
        assert time.monotonic() < end, f"timed out: {what}"
        time.sleep(1)
    print(f"ok: {what}", flush=True)


def explain_mac(since):
    support = Path(old_app.get_app_support_dir())
    crashes = Path.home() / "Library" / "Logs" / "DiagnosticReports"
    helper_logs = Path(tempfile.gettempdir()).glob("CheevoPresence-download-*/install_update.log")
    for log in (support / "logs" / "cheevo.log", *helper_logs, *crashes.glob("CheevoPresence*")):
        print("---", log)
        if log.exists():
            print(log.read_text(encoding="utf-8")[:6000])
    processes = " OR ".join(
        f'process == "{name}"' for name in ("CheevoPresence", "open", "launchservicesd", "amfid")
    )
    for command in (
        ["pgrep", "-fl", "CheevoPresence"],
        ["open", str(MAC_APP)],
        ["log", "show", "--start", since, "--style", "compact", "--predicate", processes],
    ):
        result = subprocess.run(command, capture_output=True, text=True, check=False)
        print("---", *command)
        print("\n".join((result.stdout + result.stderr).splitlines()[-150:]))


def is_2_0_installed():
    if WINDOWS:
        return WINDOWS_APP.exists() and (WINDOWS_APP.parent / "uninstall.exe").exists()
    try:
        info = plistlib.loads((MAC_APP / "Contents" / "Info.plist").read_bytes())
    except OSError:
        return False
    return info["CFBundleShortVersionString"].startswith("2.")


def main(old_asset, new_asset):
    old_pid = ended_process()
    sys.executable = str(install_old(old_asset))
    sys.frozen = True
    start_with_the_system()
    print("1.5 starts with", autostart_command())

    started = time.strftime("%Y-%m-%d %H:%M:%S")
    update(new_asset, old_pid)
    wait_for("1.5 installed 2.0", is_2_0_installed)

    new_exe = WINDOWS_APP if WINDOWS else MAC_APP / "Contents" / "MacOS" / "CheevoPresence"
    app = subprocess.Popen([new_exe, "--tray"]) if WINDOWS else None
    expected = f'"{new_exe}" --tray' if WINDOWS else f"{new_exe} --tray"
    try:
        wait_for("2.0 took over the autostart entry", lambda: autostart_command() == expected, 40)
    except AssertionError:
        if not WINDOWS:
            explain_mac(started)
        raise
    finally:
        print("2.0 starts with", autostart_command())
        if app:
            app.kill()
        else:
            subprocess.run(["pkill", "-f", str(new_exe)], check=False)


if __name__ == "__main__":
    main(*sys.argv[1:])

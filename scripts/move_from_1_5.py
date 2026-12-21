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


def explain_mac():
    log = Path(old_app.get_app_support_dir()) / "logs" / "cheevo.log"
    if log.exists():
        print(log.read_text(encoding="utf-8")[-4000:])
    about_app = 'process == "CheevoPresence" OR eventMessage CONTAINS[c] "cheevopresence"'
    system_log = ["log", "show", "--last", "3m", "--style", "compact", "--predicate", about_app]
    for command in (["pgrep", "-fl", "CheevoPresence"], system_log):
        output = subprocess.run(command, capture_output=True, text=True, check=False).stdout
        print("\n".join(output.splitlines()[:150]))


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

    update(new_asset, old_pid)
    wait_for("1.5 installed 2.0", is_2_0_installed)

    new_exe = WINDOWS_APP if WINDOWS else MAC_APP / "Contents" / "MacOS" / "CheevoPresence"
    app = subprocess.Popen([new_exe, "--tray"]) if WINDOWS else None
    expected = f'"{new_exe}" --tray' if WINDOWS else f"{new_exe} --tray"
    try:
        wait_for("2.0 took over the autostart entry", lambda: autostart_command() == expected, 40)
    except AssertionError:
        if not WINDOWS:
            explain_mac()
        raise
    finally:
        print("2.0 starts with", autostart_command())
        if app:
            app.kill()
        else:
            subprocess.run(["pkill", "-f", str(new_exe)], check=False)


if __name__ == "__main__":
    main(*sys.argv[1:])

"""Save a config with the real 1.5 code: write_old_config.py DIRECTORY SERVICE KEY."""

import sys

from desktop.platform import macos_keychain
from desktop.runtime import storage

directory, service, key = sys.argv[1:]
macos_keychain.KEYCHAIN_SERVICE = service
macos_keychain.KEYCHAIN_TOKEN_PREFIX = f"keychain://{service}/"
storage.get_config_dir = lambda platform=None: directory
storage.save_config(
    {
        "username": "bob",
        "apikey": key,
        "interval": 60,
        "timeout": 260,
        "show_total_playtime": False,
        "start_on_boot": True,
        "dev_mode": True,
    }
)

"""Run the UI-only Antheos in a lightweight Linux desktop container, viewed in a browser."""

import argparse
import os
import platform

from . import ui
from .common import ROOT, require, run
from .linux import require_docker_daemon

DESKTOP_DIR = ROOT / "tools" / "desktop"
IMAGE = "antheos-desktop:latest"
CONTAINER = "antheos-desktop"
VIEWER_URL = "http://127.0.0.1:6080/vnc.html?autoconnect=1&resize=scale"


def desktop(args: argparse.Namespace) -> None:
    if platform.system() not in {"Darwin", "Linux"}:
        raise SystemExit("antheos: desktop is supported from macOS or Linux hosts")
    require("docker")
    require_docker_daemon()

    ui.info("Building the desktop image. Docker output follows.")
    run(
        "docker",
        "build",
        "--file",
        str(DESKTOP_DIR / "Dockerfile"),
        "--build-arg",
        f"USER_UID={os.getuid()}",
        "--build-arg",
        f"USER_GID={os.getgid()}",
        "--tag",
        IMAGE,
        str(DESKTOP_DIR),
    )

    ui.info(f"Open {VIEWER_URL} in a browser once Antheos starts.")
    command = [
        "docker",
        "run",
        "--rm",
        "--init",
        "--name",
        CONTAINER,
        "--publish",
        "127.0.0.1:6080:6080",
        "--mount",
        f"type=bind,source={ROOT},target=/workspace",
        # Named volumes keep Cargo's cache and build output away from the host's macOS target/ directory.
        "--mount",
        "type=volume,source=antheos-desktop-cargo,target=/home/antheos/.cargo",
        "--mount",
        "type=volume,source=antheos-desktop-target,target=/home/antheos/target",
        "--env",
        f"ANTHEOS_DESKTOP_SIZE={args.size}",
        IMAGE,
        "./antheos",
        "run",
        "--ui",
        *([args.url] if args.url else []),
    ]
    run(*command)


def register_commands(commands) -> None:
    command = commands.add_parser(
        "desktop",
        help="Run the UI-only Antheos full screen in a Linux container, shown in a browser",
    )
    command.add_argument("--size", default="1600x1000", help="Virtual screen size (default: 1600x1000)")
    command.add_argument("url", nargs="?", help="Address to open, such as example.com")
    command.set_defaults(handler=desktop)

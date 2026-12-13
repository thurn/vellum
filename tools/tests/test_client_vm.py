"""`vellum3d-bench`, The client's count machine."""

import subprocess
from pathlib import Path

import pytest

from vellum_tools import bench, system
from vellum_tools.client import vm


def test_commands_go_to_the_named_machine_and_the_engine_keeps_its_own(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # A Linux host runs commands in a local shell, so this asserts the machine's command line.
    monkeypatch.setattr(bench.vm_host, "NATIVE", False)
    assert vm.NAME in bench.vm_command("true", vm.NAME)
    assert bench.VM in bench.vm_command("true")
    assert vm.NAME not in bench.vm_command("true")


def test_provisioning_adds_the_vulkan_drivers_to_the_engine_machine_s() -> None:
    script = vm.provision_script("1.0.0")
    assert script.startswith(bench.provision_script("1.0.0", None))
    assert "mesa-vulkan-drivers" in script
    # the client counts with Callgrind alone, so the machine needs no Gungraun runner.
    assert "gungraun" not in script
    assert "gungraun-runner" in bench.provision_script("1.0.0", "0.20.0")


def test_the_machine_s_packages_change_only_when_provisioning_installs_them(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # A Linux host is the machine itself and keeps its own upgrade settings.
    monkeypatch.setattr(vm.vm_host, "NATIVE", False)
    assert "systemctl disable --now unattended-upgrades" in vm.provision_script("1.0.0")


def test_provisioning_runs_from_the_machine_s_root(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(bench.vm_host, "NATIVE", False)
    # The sweep's worktree is outside the main checkout, the only directory the machine
    # mounts, so a command run from the checkout's own path fails to start there.
    command = bench.vm_command("true", vm.NAME, "/")
    directory_flag = "--cd" if system.WINDOWS else "--workdir"
    assert command[command.index(directory_flag) + 1] == "/"


def test_provisioning_installs_packages_as_root_without_sudo(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    # A cloud container runs as root and has no `sudo`, so the script's `$sudo` is empty. A
    # `NAME=value` that follows an empty `$sudo` is run as a command name, so the install must
    # set `DEBIAN_FRONTEND` through `env`.
    monkeypatch.setattr(vm.vm_host, "NATIVE", True)
    script = vm.provision_script("1.0.0")
    # Only the graphics install is run: the part before it needs the network and rustup.
    script = script[script.index("sudo=sudo; if") :]
    stubs = tmp_path / "bin"
    stubs.mkdir()
    log = tmp_path / "apt.log"
    (stubs / "dpkg").write_text("#!/bin/sh\nexit 1\n")
    (stubs / "apt-get").write_text(
        f'#!/bin/sh\necho "$DEBIAN_FRONTEND $*" >> {log}\n'
    )
    for stub in stubs.iterdir():
        stub.chmod(0o755)
    runner = "id() { echo 0; }\n" + script
    result = subprocess.run(
        ["/bin/sh", "-c", runner],
        env={"PATH": f"{stubs}:/usr/bin:/bin"},
        capture_output=True,
        text=True,
    )
    assert result.returncode == 0, result.stderr
    assert "noninteractive install -y -qq" in log.read_text()

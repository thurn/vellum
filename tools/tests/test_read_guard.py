"""The read hook refuses one oversized read of a Rust file and lets every other call through."""

import io
import json
import subprocess
import sys
from pathlib import Path

import pytest

from vellum_tools import read_guard


@pytest.fixture
def tree(tmp_path: Path) -> Path:
    items = "".join(f"/// {'x' * 80}\nfn item_{n}() {{}}\n\n" for n in range(300))
    (tmp_path / "big.rs").write_text(items, encoding="utf-8")
    (tmp_path / "data.rs").write_text(
        "const A: &[u8] = &[\n" + "    1,\n" * 4000 + "];\n", encoding="utf-8"
    )
    (tmp_path / "big.md").write_text("word\n" * 9000, encoding="utf-8")
    return tmp_path


def bash(command: str, cwd: Path) -> str | None:
    return read_guard.decide(
        {"tool_name": "Bash", "tool_input": {"command": command}, "cwd": str(cwd)}
    )


@pytest.mark.parametrize(
    "command",
    [
        "cat big.rs",
        "sed -n 1,500p big.rs",
        "sed -n '1,20p;30,600p' big.rs",
        "git status --short | head; sed -n '400,$p' big.rs",
        "echo a\ntail -n +200 big.rs",
        "head -n 700 big.rs && echo done",
    ],
)
def test_an_oversized_read_gets_the_outline(tree: Path, command: str) -> None:
    reason = bash(command, tree)
    assert reason is not None
    assert "just code show" in reason
    assert "fn item_140()" in reason or "fn item_20()" in reason
    assert len(reason) < 6_000


def test_cd_is_followed(tree: Path) -> None:
    assert bash(f"cd {tree} && cat big.rs", tree.parent) is not None


@pytest.mark.parametrize(
    "command",
    [
        "sed -n 1,90p big.rs; sed -n 200,290p big.rs; sed -n 400,490p big.rs",
        "cat big.rs | head -n 40",
        "cat big.rs > copy.txt",
        "FULL_READ=1 cat big.rs",
        "cat data.rs",
        "cat big.md",
        "cat missing.rs",
        'cat "$FILE.rs"',
        "cat > big.rs <<'E'\nfn a() {}\nE",
        "echo 'unclosed",
    ],
)
def test_other_commands_pass(
    tree: Path,
    command: str,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    event = {
        "tool_name": "Bash",
        "tool_input": {"command": command},
        "cwd": str(tree),
    }
    monkeypatch.setattr(sys, "stdin", io.StringIO(json.dumps(event)))
    assert read_guard.main() == 0
    assert capsys.readouterr().out == ""


def test_the_read_tool_is_sized_by_its_lines(tree: Path) -> None:
    def read(**given: object) -> str | None:
        return read_guard.decide(
            {
                "tool_name": "Read",
                "tool_input": {"file_path": str(tree / "big.rs"), **given},
            }
        )

    assert read() is not None
    assert read(offset=100, limit=80) is None


def test_the_hook_runs_as_a_plain_script(tree: Path) -> None:
    event = {
        "tool_name": "Bash",
        "tool_input": {"command": "cat big.rs"},
        "cwd": str(tree),
    }
    done = subprocess.run(
        [sys.executable, "-I", str(Path(read_guard.__file__))],
        input=json.dumps(event),
        capture_output=True,
        text=True,
        check=True,
    )
    output = json.loads(done.stdout)["hookSpecificOutput"]
    assert output["permissionDecision"] == "deny"

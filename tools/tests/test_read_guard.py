"""The read hook refuses oversized reads of Rust files and lets every other call through."""

import io
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

import pytest

from vellum_tools import read_guard


@pytest.fixture
def tree(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    # The hook keeps what a session has read below the temporary directory.
    monkeypatch.setattr(tempfile, "tempdir", str(tmp_path))
    items = "".join(f"/// {'x' * 80}\nfn item_{n}() {{}}\n\n" for n in range(300))
    (tmp_path / "big.rs").write_text(items, encoding="utf-8")
    (tmp_path / "data.rs").write_text(
        "const A: &[u8] = &[\n" + "    1,\n" * 4000 + "];\n", encoding="utf-8"
    )
    (tmp_path / "big.md").write_text("word\n" * 9000, encoding="utf-8")
    return tmp_path


def call(command: str, cwd: Path, **session: str) -> tuple[str | None, str | None]:
    given = {"command": command}
    return read_guard.decide(
        {"tool_name": "Bash", "tool_input": given, "cwd": str(cwd), **session}
    )


def bash(command: str, cwd: Path, **session: str) -> str | None:
    return call(command, cwd, **session)[0]


@pytest.mark.parametrize(
    "command",
    [
        "cat big.rs",
        "sed -n 1,500p big.rs",
        "sed -n '1,20p;30,600p' big.rs",
        "git status --short | head; sed -n '400,$p' big.rs",
        "echo a\ntail -n +200 big.rs",
        "head -n 700 big.rs && echo done",
        "sed -n 1,250p big.rs; echo; sed -n 400,650p big.rs",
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


def test_the_files_of_one_command_are_added_up(tree: Path) -> None:
    for name in ("b.rs", "c.rs"):
        (tree / name).write_text((tree / "big.rs").read_text(encoding="utf-8"))
    two = "sed -n 1,300p big.rs; sed -n 1,300p b.rs"
    assert bash(two, tree) is None
    reason = bash(f"{two}; sed -n 1,300p c.rs", tree)
    assert reason is not None
    assert "3 Rust files" in reason
    assert len(reason) < 6_000


def test_a_file_read_in_pieces_is_refused_once_for_each_limit(tree: Path) -> None:
    def piece(first: int, last: int, agent: str = "") -> str | None:
        command = f"sed -n {first},{last}p big.rs"
        return bash(command, tree, session_id="s", agent_id=agent)

    assert piece(1, 200) is None
    assert piece(100, 200) is None, "lines read again are counted once"
    assert piece(200, 330) is None
    assert piece(331, 355) is None, "a short read is never refused"
    assert piece(356, 560, agent="other") is None, "a subagent has its own count"
    reason = piece(356, 560)
    assert reason is not None
    assert "in pieces" in reason
    assert piece(356, 560) is None, "the count starts again after a refusal"


def test_a_changed_file_is_counted_from_the_start(tree: Path) -> None:
    assert bash("sed -n 1,300p big.rs", tree, session_id="s") is None
    os.utime(tree / "big.rs", ns=(1, 1))
    assert bash("sed -n 301,600p big.rs", tree, session_id="s") is None


def test_the_first_plain_read_is_told_about_just_code(tree: Path) -> None:
    grep = "grep -n item_1 big.rs"
    assert call(grep, tree, session_id="s") == (None, read_guard.NOTE)
    assert call(grep, tree, session_id="s") == (None, None)
    assert call(grep, tree, session_id="s", agent_id="a") == (None, read_guard.NOTE)
    assert call("just code show Foo", tree, session_id="t") == (None, None)
    assert call(grep, tree, session_id="t") == (None, None)
    assert call("git status", tree, session_id="u") == (None, None)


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
        "session_id": "s",
    }
    call("just code show Foo", tree, session_id="s")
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
        )[0]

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

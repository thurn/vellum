import json
import subprocess
from pathlib import Path

from vellum_tools import file_length


def write(root: Path, rel: str, lines: int) -> None:
    (root / rel).parent.mkdir(parents=True, exist_ok=True)
    (root / rel).write_text("x\n" * lines)


def test_the_check_over_a_tree(tmp_path: Path) -> None:
    long = file_length.REFUSED + 2
    write(tmp_path, "engine/crates/vellum_rules/src/cast.rs", long)
    write(tmp_path, "engine/crates/vellum_rules/src/short.rs", file_length.LIMIT)
    allowlist = tmp_path / "allowlist.json"
    allowlist.write_text(json.dumps({"engine/crates/vellum_rules/src/cast.rs": long}))
    assert file_length.check(tmp_path, allowlist) == []
    # A file crossing the limit fails, with exemptions for tests and frozen search.
    write(tmp_path, "client/crates/game_table/src/board.rs", long)
    write(tmp_path, "engine/crates/vellum_rules/src/tests/big.rs", long)
    write(tmp_path, "engine/crates/vellum_rules/src/tests.rs", long)
    write(tmp_path, "engine/crates/vellum_search_frozen/src/a.rs", long)
    write(tmp_path, "tools/tests/test_big.py", long)
    [added] = file_length.check(tmp_path, allowlist)
    assert "board.rs" in added and "not on the allowlist" in added
    (tmp_path / "client/crates/game_table/src/board.rs").unlink()
    # An allowlisted file may not grow, and must be lowered or removed as it shrinks.
    write(tmp_path, "engine/crates/vellum_rules/src/cast.rs", long + 1)
    [grew] = file_length.check(tmp_path, allowlist)
    assert "up from" in grew
    write(tmp_path, "engine/crates/vellum_rules/src/cast.rs", long - 1)
    [shrunk] = file_length.check(tmp_path, allowlist)
    assert "lower it" in shrunk
    write(tmp_path, "engine/crates/vellum_rules/src/cast.rs", 5)
    [gone] = file_length.check(tmp_path, allowlist)
    assert "remove the entry" in gone
    # Shrinking rewrites the file to match.
    assert file_length.check(tmp_path, allowlist, shrink=True) == []
    assert json.loads(allowlist.read_text()) == {}


def test_a_file_a_little_over_the_limit_passes_and_is_due(tmp_path: Path) -> None:
    allowlist = tmp_path / "allowlist.json"
    allowlist.write_text("{}")
    write(tmp_path, "tools/src/at_limit.py", 800)
    write(tmp_path, "tools/src/over.py", 801)
    write(tmp_path, "tools/src/edge.py", 860)
    assert file_length.check(tmp_path, allowlist) == []
    assert file_length.due(tmp_path) == [
        ("tools/src/edge.py", 860),
        ("tools/src/over.py", 801),
    ]
    write(tmp_path, "tools/src/refused.py", 861)
    [refused] = file_length.check(tmp_path, allowlist)
    assert "refused.py: 861 lines" in refused
    # The author is told to leave room, since a file trimmed to the limit is refused again
    # when a rebase brings in the lines of another landing.
    assert "move at least 162 lines out" in refused
    assert f"under {file_length.ROOM} lines" in refused
    assert "Do not trim it" in refused
    assert len(file_length.due(tmp_path)) == 2
    # A listed file may not grow, even below the refused length.
    (tmp_path / "tools/src/refused.py").unlink()
    allowlist.write_text(json.dumps({"tools/src/over.py": 801}))
    write(tmp_path, "tools/src/over.py", 802)
    [grew] = file_length.check(tmp_path, allowlist)
    assert "up from" in grew


def git(root: Path, *args: str) -> str:
    identity = ("-c", "user.name=t", "-c", "user.email=t@example.com")
    command = ["git", "-C", str(root), *identity, *args]
    return subprocess.run(command, check=True, capture_output=True, text=True).stdout


def test_a_refusal_names_every_move_and_the_grown_files(tmp_path: Path) -> None:
    allowlist = tmp_path / "allowlist.json"
    allowlist.write_text(json.dumps({"tools/src/listed.py": 900}))
    for name, lines in [("grows", 810), ("same", 820), ("shrinks", 830)]:
        write(tmp_path, f"tools/src/{name}.py", lines)
    write(tmp_path, "tools/src/listed.py", 900)
    git(tmp_path, "init", "-q")
    git(tmp_path, "add", ".")
    git(tmp_path, "commit", "-qm", "base")
    base = git(tmp_path, "rev-parse", "HEAD").strip()
    write(tmp_path, "tools/src/grows.py", 812)
    write(tmp_path, "tools/src/shrinks.py", 829)
    write(tmp_path, "tools/src/new.py", 805)
    # Grown files never fail the check on their own.
    assert file_length.check(tmp_path, allowlist, base=base) == []
    write(tmp_path, "tools/src/first.py", 861)
    write(tmp_path, "tools/src/second.py", 1000)
    write(tmp_path, "tools/src/listed.py", 901)
    changed = [f"tools/src/{n}.py" for n in ("grows", "shrinks", "new", "first")]
    changed += ["tools/src/second.py", "tools/src/listed.py"]
    for only in (None, changed):
        found = file_length.check(tmp_path, allowlist, only=only, base=base)
        first, listed, second, grows, new = found
        assert "first.py" in first and "move at least 162 lines" in first
        assert "listed.py" in listed and "move at least 202 lines" in listed
        assert "second.py" in second and "move at least 301 lines" in second
        assert "grows.py: 812 lines, grown from 810" in grows
        assert "new.py: 805 lines, grown from 0" in new

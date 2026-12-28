from pathlib import Path

import pytest

from vellum_tools import test_modules


def crate(root: Path, name: str = "example") -> Path:
    package = root / "engine" / "crates" / name
    source = package / "src"
    source.mkdir(parents=True)
    (package / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\n', encoding="utf-8"
    )
    return source


def test_a_test_only_module_is_allowed(tmp_path: Path) -> None:
    source = crate(tmp_path)
    (source / "lib.rs").write_text("#[cfg(test)]\nmod tests;\n", encoding="utf-8")
    (source / "tests.rs").touch()
    assert test_modules.check(tmp_path) == []


@pytest.mark.parametrize(
    "declarations, included, line",
    [
        ("mod tests;\n", "tests.rs", 1),
        ('#[path = "parser_tests.rs"]\nmod parser;\n', "parser_tests.rs", 2),
        (
            'const TEXT: &str = include_str!("tests/golden.txt");\n',
            "tests/golden.txt",
            1,
        ),
        (
            "#[cfg(test)]\nmod helpers {\n    fn test() {}\n}\nmod tests;\n",
            "tests.rs",
            5,
        ),
        ("mod parser {\n    mod tests;\n}\n", "parser/tests.rs", 2),
    ],
)
def test_an_ordinary_build_cannot_read_a_test_named_file(
    tmp_path: Path, declarations: str, included: str, line: int
) -> None:
    source = crate(tmp_path)
    (source / "lib.rs").write_text(declarations, encoding="utf-8")
    target = source / included
    target.parent.mkdir(parents=True, exist_ok=True)
    target.touch()

    (problem,) = test_modules.check(tmp_path)
    base = "engine/crates/example/src"
    assert problem.startswith(f"{base}/lib.rs:{line}: ")
    assert f"reads {base}/{included}." in problem


def test_the_check_follows_an_out_of_line_module(tmp_path: Path) -> None:
    source = crate(tmp_path)
    (source / "lib.rs").write_text("mod parser;\n", encoding="utf-8")
    (source / "parser.rs").write_text("mod tests;\n", encoding="utf-8")
    (source / "parser").mkdir()
    (source / "parser/tests.rs").touch()

    (problem,) = test_modules.check(tmp_path)
    assert problem.startswith("engine/crates/example/src/parser.rs:1: ")
    assert "reads engine/crates/example/src/parser/tests.rs." in problem


def test_a_build_script_may_scan_unreferenced_shared_source(tmp_path: Path) -> None:
    source = crate(tmp_path, "vellum_card_shared")
    (source / "tests.rs").touch()

    (problem,) = test_modules.check(tmp_path)
    assert problem.startswith("engine/crates/vellum_card_shared/src/tests.rs:1: ")
    assert "the build script reads this file" in problem

"""`just code` finds whole items by name and bounds what it prints."""

import subprocess
from pathlib import Path

import pytest

from vellum_tools import code
from vellum_tools.rust_items import bounded, outline, parse

SOURCE = """\
//! A module.
mod elsewhere;

/// Who is asked.
#[derive(
    Clone,
    Copy,
)]
pub enum Players {
    /// You.
    You,
    // Not a variant: Nobody,
    Each { of: [u8; 2], why: &'static str },
    Pair(u8, u8),
}

pub const NAMES: [&str; 2] = ["fn fake() {", "}"];

impl<'a, T: Into<Vec<u8>>> From<&'a T> for crate::Seat<T>
where
    T: Copy,
{
    const ZERO: Seat = Seat { at: 0 };

    /// Counts.
    pub(crate) const fn count(
        &self,
        by: u8,
    ) -> u8 {
        fn inner() {}
        by
    }
}

macro_rules! each {
    ($x:ident) => {};
}

struct Unit;

#[cfg(test)]
mod tests {
    #[test]
    fn counts() {}
}
"""


def test_outline_lists_items_with_their_lines() -> None:
    assert outline(parse(SOURCE)) == [
        "4-15: pub enum Players",
        "  variants You:11 Each:13 Pair:14",
        "17-17: pub const NAMES: [&str; 2]",
        "19-33: impl<'a, T: Into<Vec<u8>>> From<&'a T> for crate::Seat<T> where T: Copy,",
        "23-23:   const ZERO: Seat",
        "25-32:   pub(crate) const fn count( &self, by: u8, ) -> u8",
        "35-37: macro_rules! each",
        "39-39: struct Unit",
        "41-45: mod tests",
    ]


def test_outline_of_a_range_leaves_out_other_items() -> None:
    assert outline(parse(SOURCE), 38, 40) == ["39-39: struct Unit"]


def test_bounded_says_how_much_it_left_out() -> None:
    assert (
        bounded(["aaaa", "bbbb", "cccc"], 10, "ask")
        == "aaaa\nbbbb\n... 1 more lines: ask"
    )
    assert bounded(["a" * 20], 10, "ask") == "a" * 10 + "..."


@pytest.fixture
def tree(tmp_path: Path) -> Path:
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)
    files = {
        "engine/crates/a/src/players.rs": SOURCE,
        "engine/crates/a/src/lib.rs": "use x::Players;\nfn go(p: Players) { Players::You; }\n",
        "engine/cards/c/set/card.rs": "const WHO: Players = Players::You;\n",
    }
    for name, text in files.items():
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return tmp_path


def show(tree: Path, *symbols: str, full: bool = False) -> str:
    text, errors = code.show(tree, tree, list(symbols), None, full)
    assert not errors
    return text


def test_show_prints_a_method_and_a_variant_with_their_comments(tree: Path) -> None:
    method = show(tree, "Seat::count")
    assert method.startswith("== engine/crates/a/src/players.rs:25-32\n    /// Counts.")
    assert method.endswith("        by\n    }")
    variant = show(tree, "Players::You")
    assert variant.endswith("    /// You.\n    You,")


def test_show_finds_the_item_that_holds_a_line(tree: Path) -> None:
    shown = show(tree, "players.rs:30")
    assert "pub(crate) const fn count(" in shown
    assert "ZERO" not in shown


def test_show_outlines_an_item_that_is_too_long(
    tree: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(code, "ITEM_CHARS", 100)
    assert "variants You:11" in show(tree, "Players")
    assert "Clone," in show(tree, "Players", full=True)


def test_show_finds_a_name_given_with_the_wrong_owner_or_none(tree: Path) -> None:
    wrong = show(tree, "table::count")
    assert wrong.startswith("code: no item table::count, but count is defined here:")
    assert "pub(crate) const fn count(" in wrong
    variant = show(tree, "Pair")
    assert variant.endswith("    Pair(u8, u8),")


def test_show_prefers_the_definition_under_a_given_owner(tree: Path) -> None:
    for name in ("b", "c"):
        path = tree / f"engine/crates/{name}/src/lib.rs"
        path.parent.mkdir(parents=True)
        path.write_text(f"fn go_{name}() {{}}\nstruct Same;\n", encoding="utf-8")
    shown = show(tree, "b::Same")
    assert "engine/crates/b/src/lib.rs:2-2" in shown
    assert "engine/crates/c" not in shown


def test_a_name_with_no_definition_is_refused(tree: Path) -> None:
    text, errors = code.show(tree, tree, ["Nobody", "Unit"], None, False)
    assert text.endswith("struct Unit;")
    assert len(errors) == 1 and errors[0].startswith("no definition of Nobody")


def test_uses_skips_imports_and_only_counts_cards(tree: Path) -> None:
    printed = code.uses(tree, "Players", None)
    assert "1 card files, such as engine/cards/c/set/card.rs" in printed
    assert "  2: fn go(p: Players)" in printed
    assert "use x::Players" not in printed
    for within in ("cards", "engine/cards", "engine/cards/c/set/card.rs"):
        printed = code.uses(tree, "Players", within)
        assert "const WHO" in printed
        assert "fn go" not in printed


def test_show_lists_the_definitions_past_its_bound(
    tree: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(code, "SHOW_CHARS", 260)
    printed = show(tree, "Seat::count", "Players", "Unit")
    assert "fn inner() {}" in printed
    assert "Each {" not in printed
    assert "engine/crates/a/src/players.rs:4-15: pub enum Players" in printed
    assert "struct Unit;" in printed
    assert "Each {" in show(tree, "Seat::count", "Players", full=True)
    # A long definition asked for first does not take the room of the short ones after it.
    printed = show(tree, "Players", "Seat::count", "Unit")
    assert "fn inner() {}" in printed and "struct Unit;" in printed
    assert "Each {" not in printed


def test_show_prints_only_the_lines_near_one_in_a_long_item(tree: Path) -> None:
    path = tree / "engine/crates/a/src/long.rs"
    lines = "".join(f"    step({n});\n" for n in range(200))
    path.write_text(f"fn long() {{\n{lines}}}\n", encoding="utf-8")
    printed = show(tree, "long.rs:100")
    assert printed.startswith(
        "== engine/crates/a/src/long.rs:80-120, part of 1-202: fn long()"
    )
    assert "step(98);" in printed and "step(150);" not in printed
    assert "step(150);" in show(tree, "long.rs:100-152")
    assert "step(199);" in show(tree, "long.rs:100", full=True)


def test_uses_finds_a_method_given_with_its_owner(tree: Path) -> None:
    printed = code.uses(tree, "Seat::count", None)
    assert printed.startswith("code: no Seat::count as written, but count occurs here:")
    assert "pub(crate) const fn count(" in printed


def test_a_file_name_and_line_mean_the_file_with_an_item_there(tree: Path) -> None:
    for name in ("b", "c"):
        path = tree / f"engine/crates/vellum_{name}/src/players.rs"
        path.parent.mkdir(parents=True)
        path.write_text(f"struct In{name.upper()};\n", encoding="utf-8")
    assert "fn count(" in show(tree, "players.rs:30")
    text, errors = code.show(tree, tree, ["players.rs:1"], None, False)
    assert not text
    assert "names 2 files with an item at line 1:" in errors[0]
    assert "engine/crates/vellum_b/src/players.rs" in errors[0]
    # The crate may be given without its prefix.
    assert "struct InB;" in show(tree, "b/src/players.rs:1")


def test_uses_counts_a_common_name_by_crate_and_then_by_directory(
    tree: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(code, "USES_LISTED", 4)
    for file, times in (("b/src/lib.rs", 1), ("b/src/deep/on.rs", 5)):
        path = tree / "engine/crates" / file
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("fn f() { Players::You; }\n" * times, encoding="utf-8")
    lines = code.uses(tree, "Players", None).splitlines()
    assert lines[1].startswith("1 card files")
    assert lines[-2:] == ["    6 engine/crates/b", "    2 engine/crates/a"]
    lines = code.uses(tree, "Players", "crates/b/").splitlines()
    assert lines[-2:] == ["    5 engine/crates/b/src/deep", "    1 engine/crates/b/src"]
    # One file is listed, and so are cards that were asked for.
    assert "  5: fn f()" in code.uses(tree, "Players", "deep/on.rs")
    assert "const WHO" in code.uses(tree, "Players", "engine/cards")

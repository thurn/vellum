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


def test_show_prints_a_method_and_a_variant_with_their_comments(tree: Path) -> None:
    method = code.show(tree, tree, "Seat::count", None, False)
    assert method.startswith("== engine/crates/a/src/players.rs:25-32\n    /// Counts.")
    assert method.endswith("        by\n    }")
    variant = code.show(tree, tree, "Players::You", None, False)
    assert variant.endswith("    /// You.\n    You,")


def test_show_finds_the_item_that_holds_a_line(tree: Path) -> None:
    shown = code.show(tree, tree, "players.rs:30", None, False)
    assert "pub(crate) const fn count(" in shown
    assert "ZERO" not in shown


def test_show_outlines_an_item_that_is_too_long(
    tree: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(code, "ITEM_CHARS", 100)
    assert "variants You:11" in code.show(tree, tree, "Players", None, False)
    assert "Clone," in code.show(tree, tree, "Players", None, True)


def test_show_finds_a_name_given_with_the_wrong_owner_or_none(tree: Path) -> None:
    wrong = code.show(tree, tree, "table::count", None, False)
    assert wrong.startswith("code: no item table::count, but count is defined here:")
    assert "pub(crate) const fn count(" in wrong
    variant = code.show(tree, tree, "Pair", None, False)
    assert variant.endswith("    Pair(u8, u8),")


def test_show_prefers_the_definition_under_a_given_owner(tree: Path) -> None:
    for name in ("b", "c"):
        path = tree / f"engine/crates/{name}/src/lib.rs"
        path.parent.mkdir(parents=True)
        path.write_text(f"fn go_{name}() {{}}\nstruct Same;\n", encoding="utf-8")
    shown = code.show(tree, tree, "b::Same", None, False)
    assert "engine/crates/b/src/lib.rs:2-2" in shown
    assert "engine/crates/c" not in shown


def test_a_name_with_no_definition_is_refused(tree: Path) -> None:
    with pytest.raises(code.CodeError, match="no definition of Nobody"):
        code.show(tree, tree, "Nobody", None, False)


def test_uses_skips_imports_and_only_counts_cards(tree: Path) -> None:
    printed = code.uses(tree, "Players", None)
    assert "1 card files, such as engine/cards/c/set/card.rs" in printed
    assert "  2: fn go(p: Players)" in printed
    assert "use x::Players" not in printed
    for within in ("cards", "engine/cards", "engine/cards/c/set/card.rs"):
        printed = code.uses(tree, "Players", within)
        assert "const WHO" in printed
        assert "fn go" not in printed

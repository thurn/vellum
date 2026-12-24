from pathlib import Path

import pytest

from vellum_tools import scenario_guards

GUARD = '#[cfg(feature = "scenarios")]\n'
CARD = "pub static CARD: CardDef = card();\n\n"
MODULE = "pub mod scenarios {\n}\n"


@pytest.mark.parametrize(
    "text",
    [
        CARD,
        CARD + GUARD + MODULE,
        CARD + GUARD + "// Why.\n#[allow(dead_code)]\n" + MODULE,
        CARD + "// pub mod scenarios {\n",
    ],
)
def test_guarded_scenarios_pass(text: str) -> None:
    assert scenario_guards.unguarded_lines(text) == []


@pytest.mark.parametrize(
    "text, line",
    [
        (CARD + MODULE, 3),
        (CARD + "// " + GUARD + MODULE, 4),
        (CARD + '#[cfg(feature = "other")]\n' + MODULE, 4),
        (GUARD + "use crate::prelude::*;\n" + MODULE, 3),
        (MODULE, 1),
    ],
)
def test_unguarded_scenarios_fail(text: str, line: int) -> None:
    assert scenario_guards.unguarded_lines(text) == [line]


def test_the_check_names_the_card_file(tmp_path: Path) -> None:
    card = tmp_path / "engine/cards/cards_1993/lea/shatter.rs"
    card.parent.mkdir(parents=True)
    card.write_text(CARD + MODULE)
    (found,) = scenario_guards.check(tmp_path)
    assert found.startswith("engine/cards/cards_1993/lea/shatter.rs:3: ")

from pathlib import Path

from vellum_tools import choice_position


def write(root: Path, rel: str, text: str) -> None:
    (root / rel).parent.mkdir(parents=True, exist_ok=True)
    (root / rel).write_text(text)


CAST = "let c = Choice(i as u16);\n"
SEARCH = "engine/crates/vellum_search/src"


def test_answers_from_positions_go_through_choice_at(tmp_path: Path) -> None:
    # Tests, the frozen AI, comments, literals and `Choice::at` pass.
    write(tmp_path, f"{SEARCH}/long/tests.rs", CAST)
    write(tmp_path, "engine/crates/vellum_search/tests/all/mcts.rs", CAST)
    write(tmp_path, "engine/crates/vellum_search_frozen/src/rollout.rs", CAST)
    write(
        tmp_path,
        f"{SEARCH}/simple.rs",
        "let c = Choice::at(i); // not Choice(i as u16)\nlet d = Choice(0);\n",
    )
    assert choice_position.check(tmp_path) == []
    write(tmp_path, f"{SEARCH}/mcts.rs", "\n" + CAST)
    write(
        tmp_path,
        "engine/crates/vellum_view/src/preview.rs",
        'Choice(u16::try_from(i).expect("fits"))\n',
    )
    cast, checked = choice_position.check(tmp_path)
    assert cast.startswith(f"{SEARCH}/mcts.rs:2: ")
    assert checked.startswith("engine/crates/vellum_view/src/preview.rs:1: ")
    assert "Choice::at" in cast

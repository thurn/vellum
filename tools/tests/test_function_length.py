"""`source:function-length`: what counts toward a function's length, and the allowlist."""

from __future__ import annotations

import json
from pathlib import Path

from vellum_tools import function_length

SOURCE = "engine/crates/fixture/src/lib.rs"


def problems(
    root: Path, body: list[str], allowed: dict[str, int] | None = None
) -> list[str]:
    """The check's findings for a crate whose one method `Card::read` has `body`."""
    source = root / SOURCE
    source.parent.mkdir(parents=True, exist_ok=True)
    lines = ["impl Card {", "    fn read(&self) {", *body, "    }", "}", ""]
    source.write_text("\n".join(lines))
    allowlist = root / "allowlist.json"
    allowlist.write_text(json.dumps(allowed or {}))
    return function_length.check(root, allowlist, only=[SOURCE])


def statements(count: int) -> list[str]:
    return [f"        step({n});" for n in range(count)]


def arms(count: int) -> list[str]:
    """A `match` with `count` arms in the shapes rustfmt gives short ones."""
    found = ["        match self.kind {"]
    for n in range(count):
        found += [
            f"            Kind::A{n}",
            f"            | Kind::B{n} => {n},",
            f"            Kind::C{n} {{ left, right }} => {{",
            "                // A comment, and a brace in a string: }",
            '                join(left, right, "}")',
            "            }",
        ]
    return [*found, "        }"]


def test_short_cases_count_once_however_many_there_are(tmp_path: Path) -> None:
    lists = [
        "        let table = [",
        *[f"            ({n}, {n})," for n in range(120)],
        "        ];",
        "        let card = Card {",
        *[f"            field_{n}: {n}," for n in range(120)],
        "        };",
        "        let known = matches!(",
        "            self.kind,",
        *[f"            | Kind::A{n}" for n in range(120)],
        "        );",
    ]
    for count in (60, 61):
        assert problems(tmp_path, [*arms(count), *lists]) == []


def test_a_long_function_or_a_long_arm_is_refused(tmp_path: Path) -> None:
    assert problems(tmp_path, statements(100)) == []
    (found,) = problems(tmp_path, statements(101))
    assert f"{SOURCE}::Card::read: 101 lines" in found

    long_arm = [
        "        match self.kind {",
        "            Kind::A => 1,",
        "            Kind::B => {",
        *[f"    {line}" for line in statements(110)],
        "            }",
        "        }",
    ]
    (found,) = problems(tmp_path, long_arm)
    assert f"{SOURCE}::Card::read" in found


def test_punctuation_inside_an_arm_or_entry_hides_no_code(tmp_path: Path) -> None:
    turbofish = [
        "        match self.kind {",
        "            Kind::A => input",
        "                .collect::<Result<Vec<_>, _>>()?",
        *[f"                .step({n})" for n in range(110)],
        "                .done(),",
        "            Kind::B => 0,",
        "        }",
    ]
    macro = ["        cfg_if! {", *statements(110), "        }"]
    for body in (turbofish, macro):
        (found,) = problems(tmp_path, body)
        assert f"{SOURCE}::Card::read" in found

    fields = [f"            field_{n}: {n}," for n in range(120)]
    literal = ["        let card = Card {", "            buf: [0; 4],", *fields]
    assert problems(tmp_path, [*literal, "        };"]) == []


def test_a_listed_function_takes_another_case_but_not_another_line(
    tmp_path: Path,
) -> None:
    key = f"{SOURCE}::Card::read"
    # 101 statements, then the `match`, its closing brace and one line for its arms.
    allowed = {key: 104}
    for count in (1, 2):
        assert problems(tmp_path, [*statements(101), *arms(count)], allowed) == []
    (grown,) = problems(tmp_path, [*statements(102), *arms(2)], allowed)
    assert "may not grow" in grown
    (gone,) = problems(tmp_path, statements(3), allowed)
    assert "remove the entry" in gone

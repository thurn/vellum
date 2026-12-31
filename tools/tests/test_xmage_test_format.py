import json
import unittest
from pathlib import Path
from typing import cast

from vellum_tools.xmage_test_format import problems

FIXTURES: Path = Path(__file__).parent / "fixtures" / "xmage_tests"


def fixture(name: str) -> dict[str, object]:
    text = (FIXTURES / f"{name}.json").read_text(encoding="utf-8")
    return cast(dict[str, object], json.loads(text))


class XmageTestFormatTest(unittest.TestCase):
    def test_every_fixture_has_its_java_and_no_problems(self) -> None:
        names = sorted(path.stem for path in FIXTURES.glob("*.json"))
        self.assertEqual(sorted(path.stem for path in FIXTURES.glob("*.java")), names)
        self.assertEqual(len(names), 6)
        for name in names:
            with self.subTest(name):
                self.assertEqual(problems(fixture(name)), [])

    def test_a_misspelled_field_is_reported(self) -> None:
        record = fixture("cast_and_wait")
        record["actons"] = record.pop("actions")
        self.assertEqual(problems(record), ["actons: unknown field"])

    def test_an_unknown_check_is_reported(self) -> None:
        record = fixture("cast_and_wait")
        record["checks"] = [{"check": "poison", "player": "A", "value": 1}]
        self.assertEqual(
            problems(record), ["checks[0].check: 'poison' is not a known check"]
        )

    def test_a_missing_hash_is_reported(self) -> None:
        record = fixture("cast_and_wait")
        del record["hash"]
        self.assertEqual(problems(record), ["hash: missing"])

    def test_a_check_during_the_game_needs_its_place_among_the_actions(self) -> None:
        record = fixture("check_mid_turn")
        del cast(list[dict[str, object]], record["checks"])[0]["after"]
        self.assertEqual(problems(record), ["checks[0].after: missing"])


if __name__ == "__main__":
    unittest.main()

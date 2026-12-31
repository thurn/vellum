import json
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from vellum_tools.xmage_test_format import Record, problems
from vellum_tools.xmage_test_parse import TESTS, folder, parse

FIXTURES: Path = Path(__file__).parent / "fixtures" / "xmage_tests"
END = """
        setStopAt(1, PhaseStep.BEGIN_COMBAT);
        execute();
"""


def java(body: str, members: str = "") -> str:
    return (
        "public class InlineTest extends CardTestPlayerBase {\n"
        f"{members}\n    @Test\n    public void testIt() {{\n{body}{END}    }}\n}}\n"
    )


def read(source: str) -> Record:
    records = parse(source, "cards/inline/InlineTest.java")
    assert len(records) == 1
    assert problems(records[0]) == [], problems(records[0])
    return records[0]


class XmageTestParseTest(unittest.TestCase):
    def test_every_fixture_pair(self) -> None:
        for path in sorted(FIXTURES.glob("*.java")):
            with self.subTest(path.stem):
                found = parse(
                    path.read_text(encoding="utf-8"), f"cards/fixtures/{path.name}"
                )
                wanted = path.with_suffix(".json").read_text(encoding="utf-8")
                self.assertEqual(found, [json.loads(wanted)])

    def test_constants_and_their_arithmetic_are_resolved(self) -> None:
        record = read(
            java(
                """
        final int drawn = 2;
        String wurm = prefix + " Wurm";
        addCard(Zone.HAND, playerA, wurm, drawn + 1);
        setLife(playerB, (LIFE - drawn * 3) - 1);
        setChoice(playerA, "X=" + drawn);
""",
                members=(
                    '    private static final String prefix = "Craw";\n'
                    "    static final int LIFE = 20;"
                ),
            )
        )
        self.assertEqual(record.get("setup", [])[0]["card"], "Craw Wurm")
        self.assertEqual(record.get("setup", [])[0]["count"], 3)
        self.assertEqual(record.get("life"), {"B": 13})
        self.assertEqual(record.get("answers"), {"A": {"choices": [{"x": 2}]}})

    def test_slashes_in_a_string_and_a_call_over_lines(self) -> None:
        record = read(
            java(
                """
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, // not the name
                "Fire // Ice", "Bear^targetPlayer=PlayerB", /* ; */ true);
"""
            )
        )
        cast = record.get("actions", [])[0]
        self.assertEqual(cast.get("card"), "Fire // Ice")
        self.assertEqual(cast.get("targets"), ["Bear", {"player": "B"}])
        self.assertEqual([a["do"] for a in record.get("actions", [])], ["cast", "wait"])

    def test_nested_calls_are_named_and_left_out(self) -> None:
        record = read(
            java(
                """
        Assert.assertEquals("x", 1, getPermanent("Bear", playerA).getPower().getValue());
        assertLife(playerA, 20);
"""
            )
        )
        self.assertEqual(
            record.get("unsupported"),
            ["call Assert.assertEquals", "assert before execute"],
        )

    def test_before_runs_first_and_is_not_hashed(self) -> None:
        before = (
            "    @Before\n    public void start() {\n"
            '        addCard(Zone.BATTLEFIELD, playerA, "Forest");\n    }'
        )
        body = '        addCard(Zone.HAND, playerA, "Shock");\n'
        record = read(java(body, members=before))
        self.assertEqual(
            [entry["card"] for entry in record.get("setup", [])], ["Forest", "Shock"]
        )
        self.assertEqual(record["hash"], read(java(body))["hash"])

    def test_ignore_is_a_reason(self) -> None:
        record = read(java("", members='    @Ignore("later")'))
        self.assertEqual(record.get("unsupported"), ["ignored by XMage"])

    def test_only_the_tests_that_call_a_helper_are_marked(self) -> None:
        source = """
public class InlineTest extends CardTestPlayerBase {
    private void cast() { execute(); }
    @Test
    public void testHelped() { cast(); }
    @Test
    public void testPlain() { execute(); }
}
"""
        found = parse(source, "a.java")
        self.assertEqual(found[0].get("unsupported"), ["helper method"])
        self.assertIsNone(found[1].get("unsupported"))
        self.assertEqual(found[1].get("stop"), {"turn": 2, "step": "Untap"})

    def test_a_folder_is_read_with_its_subfolders_in_order(self) -> None:
        with TemporaryDirectory() as directory:
            for name in ("cards/copy/b/B.java", "cards/copy/a/A.java"):
                path = Path(directory) / TESTS / name
                path.parent.mkdir(parents=True)
                path.write_text(java(""), encoding="utf-8")
            found = [record["id"] for record in folder(Path(directory), "cards/copy")]
        self.assertEqual(
            found,
            ["cards/copy/a/A.java::testIt", "cards/copy/b/B.java::testIt"],
        )


if __name__ == "__main__":
    unittest.main()

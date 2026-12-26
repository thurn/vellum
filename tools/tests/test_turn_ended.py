"""The `Stop` hook names the session Ignite knows, and relays only Ignite's `block`."""

import io
import json
import sys
from pathlib import Path

import pytest

from vellum_tools import turn_ended

DESKTOP = {"CLAUDE_CODE_HOST_SESSION_ID": "local_w1"}
CLOUD_SESSION = "cse_0123456789abcdefghijKLMN"
ON_WINDOWS: bool = sys.platform == "win32"


def no_cloud(tmp_path: Path) -> dict[str, str]:
    """An environment whose cloud folder holds no session file."""
    return {"IGNITE_CLOUD_DIR": str(tmp_path / "none")}


def cloud(tmp_path: Path) -> dict[str, str]:
    """An environment with a saved cloud session and neither session variable."""
    folder = tmp_path / "cloud"
    folder.mkdir()
    saved = {"listener": "https://hub", "tokens": {"session": CLOUD_SESSION}}
    (folder / "session.json").write_text(json.dumps(saved))
    return {"IGNITE_CLOUD_DIR": str(folder)}


def test_the_session_is_the_one_ignite_records(tmp_path: Path) -> None:
    assert turn_ended.session(DESKTOP) == "local_w1"
    assert turn_ended.session({"IGNITE_SESSION": "local_x", **DESKTOP}) == "local_x"
    assert turn_ended.session(no_cloud(tmp_path)) is None
    terminal = {"CLAUDE_CODE_SESSION_ID": "59391641-5fb0-449d-ae18-bef84f0198bf"}
    assert turn_ended.session(terminal) == terminal["CLAUDE_CODE_SESSION_ID"]
    assert turn_ended.session({**terminal, **DESKTOP}) == "local_w1"


def test_a_cloud_session_file_names_the_session(tmp_path: Path) -> None:
    env = cloud(tmp_path)
    assert turn_ended.command({}, env, 7) == [
        "ignite",
        "turn-ended",
        "--session",
        CLOUD_SESSION,
        "--parent",
        "7",
    ]
    assert turn_ended.session({**env, **DESKTOP}) == "local_w1"


def test_a_first_stop_sends_the_last_message_without_again() -> None:
    event = {
        "session_id": "cli-uuid",
        "stop_hook_active": False,
        "last_assistant_message": "Left the tree as it is.",
    }
    assert turn_ended.command(event, DESKTOP) == [
        "ignite",
        "turn-ended",
        "--session",
        "local_w1",
        "--transcript",
        "cli-uuid",
        "--note",
        "Left the tree as it is.",
    ]


@pytest.mark.parametrize("event", [{}, {"session_id": ""}, {"session_id": 7}])
def test_a_stop_without_a_transcript_id_names_none(event: dict[str, object]) -> None:
    assert turn_ended.command(event, DESKTOP) == [
        "ignite",
        "turn-ended",
        "--session",
        "local_w1",
    ]


@pytest.mark.skipif(ON_WINDOWS, reason="the stand-in `ignite` is a script")
def test_an_ignite_that_refuses_the_transcript_is_asked_without_it(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    calls = tmp_path / "calls"
    ignite = tmp_path / "ignite"
    ignite.write_text(
        f"#!{sys.executable}\n"
        "import sys\n"
        f"open({str(calls)!r}, 'a').write(' '.join(sys.argv[1:]) + '\\n')\n"
        "if '--transcript' in sys.argv:\n"
        "    sys.exit(1)\n"
        "print('block    Land T.1.')\n"
    )
    ignite.chmod(0o755)
    monkeypatch.setenv("PATH", str(tmp_path))
    monkeypatch.setenv("IGNITE_SESSION", "local_w1")
    monkeypatch.setattr("sys.stdin", io.StringIO('{"session_id": "cli-uuid"}'))

    assert turn_ended.main() == 0

    first, second = calls.read_text().splitlines()
    assert "--transcript cli-uuid" in first
    assert second == first.replace(" --transcript cli-uuid", "")
    assert json.loads(capsys.readouterr().out) == {
        "decision": "block",
        "reason": "Land T.1.",
    }


def test_the_hook_passes_its_parent_process() -> None:
    assert turn_ended.command({}, DESKTOP, 4242) == [
        "ignite",
        "turn-ended",
        "--session",
        "local_w1",
        "--parent",
        "4242",
    ]


def test_a_second_stop_sends_the_last_message_as_the_note() -> None:
    event = {"stop_hook_active": True, "last_assistant_message": "  Blocked on T.9.  "}
    assert turn_ended.command(event, DESKTOP) == [
        "ignite",
        "turn-ended",
        "--session",
        "local_w1",
        "--again",
        "--note",
        "Blocked on T.9.",
    ]


def test_a_session_ignite_cannot_name_is_let_go(tmp_path: Path) -> None:
    assert turn_ended.command({"stop_hook_active": True}, no_cloud(tmp_path)) is None
    broken = tmp_path / "broken"
    broken.mkdir()
    (broken / "session.json").write_text("not json")
    assert turn_ended.session({"IGNITE_CLOUD_DIR": str(broken)}) is None


def test_the_last_message_falls_back_to_the_transcript(tmp_path: Path) -> None:
    transcript = tmp_path / "t.jsonl"
    lines = [
        {"message": {"role": "assistant", "content": "first"}},
        {"message": {"role": "user", "content": "hi"}},
        {
            "message": {
                "role": "assistant",
                "content": [
                    {"type": "text", "text": "Landing refused by T.9."},
                    {"type": "tool_use", "name": "Bash"},
                ],
            }
        },
        {"message": {"role": "assistant", "content": [{"type": "tool_use"}]}},
    ]
    transcript.write_text(
        "\n".join(json.dumps(line) for line in lines) + "\nnot json\n"
    )
    event = {"transcript_path": str(transcript)}
    assert turn_ended.last_message(event) == "Landing refused by T.9."
    assert turn_ended.last_message({"transcript_path": str(tmp_path / "x")}) == ""


def test_only_a_block_verdict_becomes_a_decision() -> None:
    block = "block    You are ending your turn while you hold T.1.\n"
    assert turn_ended.decision(block) == {
        "decision": "block",
        "reason": "You are ending your turn while you hold T.1.",
    }
    assert turn_ended.decision("pass     holds no ticket\n") is None
    assert turn_ended.decision("released T.1 from local_w1\n") is None
    assert turn_ended.decision("") is None

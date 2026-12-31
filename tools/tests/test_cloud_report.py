"""The cloud report hook posts a session's digest and usage once, retries after a failure and
does nothing without a report token."""

import json
import shutil
import threading
from collections.abc import Iterator
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

import pytest

from vellum_tools import cloud_report

FIXTURE: Path = Path(__file__).parent / "fixtures" / "cloud-session-transcript.jsonl"
SESSION: str = "sess-1"


class FakeHub:
    """A hub on localhost that records every request and can be made to fail."""

    def __init__(self) -> None:
        self.requests: list[tuple[str, str, str | None, bytes]] = []
        self.status: int = 200
        hub = self

        class Handler(BaseHTTPRequestHandler):
            def handle_request(self) -> None:
                length = int(self.headers.get("Content-Length", "0"))
                body = self.rfile.read(length)
                hub.requests.append(
                    (self.command, self.path, self.headers.get("Authorization"), body)
                )
                self.send_response(hub.status)
                self.send_header("Content-Length", "2")
                self.end_headers()
                self.wfile.write(b"{}")

            do_POST = handle_request  # noqa: N815
            do_PUT = handle_request  # noqa: N815

            def log_message(self, *args: object) -> None:
                pass

        self.server: ThreadingHTTPServer = ThreadingHTTPServer(
            ("127.0.0.1", 0), Handler
        )
        self.thread: threading.Thread = threading.Thread(
            target=self.server.serve_forever, daemon=True
        )
        self.thread.start()

    @property
    def address(self) -> str:
        return f"http://127.0.0.1:{self.server.server_address[1]}"

    def posted(self, path: str) -> list[dict[str, object]]:
        return [
            json.loads(body)
            for _, route, _, body in self.requests
            if route == f"/cloud/v1{path}"
        ]


@pytest.fixture
def hub() -> Iterator[FakeHub]:
    fake = FakeHub()
    yield fake
    fake.server.shutdown()
    fake.server.server_close()


class Session:
    """A home with the transcript, a cloud directory with a report token and a state directory."""

    def __init__(self, root: Path, hub: FakeHub) -> None:
        self.home: Path = root / "home"
        self.projects: Path = self.home / ".claude" / "projects" / "-home-user-vellum"
        self.projects.mkdir(parents=True)
        self.transcript: Path = self.projects / f"{SESSION}.jsonl"
        self.cloud: Path = root / "cloud"
        self.cloud.mkdir()
        self.write_session(hub.address)
        self.state: Path = root / "state"
        self.state.mkdir()
        self.env: dict[str, str] = {
            "IGNITE_CLOUD_DIR": str(self.cloud),
            "CLAUDE_CODE_SESSION_ID": SESSION,
        }

    def write_session(self, listener: str, report_token: str = "igcr_token") -> None:
        """The session file as `ignite start --cloud-code` writes it (`CloudSessionFile`)."""
        tokens = {
            "session": SESSION,
            "ticket": "T.1",
            "machine": f"cloud-{SESSION}",
            "work_token": "igcw_work",
            "work_expires_at": "2026-12-03T00:00:00Z",
            "report_token": report_token,
            "report_expires_at": "2026-12-03T02:00:00Z",
        }
        session_file = self.cloud / "session.json"
        session_file.write_text(json.dumps({"listener": listener, "tokens": tokens}))

    def call(self, name: str = "PostToolUse") -> int:
        return cloud_report.run(
            {"hook_event_name": name}, self.env, self.home, self.state
        )


@pytest.fixture
def session(tmp_path: Path, hub: FakeHub) -> Session:
    made = Session(tmp_path, hub)
    shutil.copy(FIXTURE, made.transcript)
    return made


def test_digest_lines_are_posted_once(session: Session, hub: FakeHub) -> None:
    assert session.call() == 0
    assert session.call() == 0
    digests = hub.posted("/digest")
    assert len(digests) == 1
    lines = digests[0]["lines"]
    assert [(line["kind"], line["text"]) for line in lines] == [  # type: ignore[index]
        ("assistant", "Reading the files."),
        ("tool", "Bash: ls tools\nmore"),
        ("tool_result", "a.py\nb.py"),
        ("tool", "Bash: ignite land"),
        ("tool_result", "landed"),
        ("assistant", "Done."),
    ]
    assert [line["index"] for line in lines] == list(range(6))  # type: ignore[index]
    assert [line.get("call") for line in lines] == [None, None, 1, None, 3, None]  # type: ignore[attr-defined]
    assert {line["session"] for line in lines} == {SESSION}  # type: ignore[index]
    assert digests[0]["model"] == "claude-sonnet-5-5"
    assert {auth for _, _, auth, _ in hub.requests} == {"Bearer igcr_token"}


def test_a_long_command_is_posted_whole(session: Session, hub: FakeHub) -> None:
    command = "\n".join(f"echo line {number}" for number in range(300))
    block = {
        "type": "tool_use",
        "id": "a",
        "name": "Bash",
        "input": {"command": command},
    }
    event = {"type": "assistant", "message": {"content": [block]}}
    session.transcript.write_text(json.dumps(event) + "\n")
    session.call()
    (digest,) = hub.posted("/digest")
    assert digest["lines"][0]["text"] == f"Bash: {command}"  # type: ignore[index]


def test_new_lines_continue_the_numbering(session: Session, hub: FakeHub) -> None:
    whole = FIXTURE.read_text().splitlines(keepends=True)
    session.transcript.write_text("".join(whole[:4]))
    session.call()
    session.transcript.write_text("".join(whole))
    session.call()
    first, second = hub.posted("/digest")
    assert [line["index"] for line in second["lines"]] == [3, 4, 5]  # type: ignore[index]
    assert second["lines"][1]["call"] == 3  # type: ignore[index]
    assert len(first["lines"]) == 3  # type: ignore[arg-type]


def test_a_partial_last_line_waits(session: Session, hub: FakeHub) -> None:
    whole = FIXTURE.read_text()
    session.transcript.write_text(whole + '{"type":"assistant","message":')
    session.call("Stop")
    assert len(hub.posted("/digest")[0]["lines"]) == 6  # type: ignore[arg-type]


def test_usage_is_one_request_per_request_id(session: Session, hub: FakeHub) -> None:
    session.call("Stop")
    (usage,) = hub.posted("/usage")
    requests = usage["requests"]
    assert [request["request"] for request in requests] == ["req_1", "req_2", "req_3"]  # type: ignore[index]
    # `req_1` was written twice, and its later, larger usage counts once.
    assert requests[0]["output_tokens"] == 20  # type: ignore[index]
    assert sum(request["output_tokens"] for request in requests) == 31  # type: ignore[index, union-attr]
    assert sum(request["cache_read_input_tokens"] for request in requests) == 230  # type: ignore[index, union-attr]
    assert requests[0]["at"] == "2026-12-01T10:00:02.000Z"  # type: ignore[index]
    session.call("Stop")
    assert len(hub.posted("/usage")) == 1


def test_the_request_still_streaming_waits_for_the_stop(
    session: Session, hub: FakeHub
) -> None:
    session.call("PostToolUse")
    (usage,) = hub.posted("/usage")
    assert [r["request"] for r in usage["requests"]] == ["req_1", "req_2"]  # type: ignore[index]
    session.call("Stop")
    assert [r["request"] for r in hub.posted("/usage")[1]["requests"]] == ["req_3"]  # type: ignore[index]


def test_subagent_requests_are_posted_once(session: Session, hub: FakeHub) -> None:
    def reply(request: str, output: int) -> str:
        event = {
            "type": "assistant",
            "isSidechain": True,
            "requestId": request,
            "timestamp": "2026-12-01T10:01:00.000Z",
            "message": {
                "model": "claude-haiku-5-5",
                "usage": {"input_tokens": 1, "output_tokens": output},
                "content": [],
            },
        }
        return json.dumps(event) + "\n"

    def posted() -> list[tuple[str, int]]:
        return [
            (request["request"], request["output_tokens"])
            for usage in hub.posted("/usage")
            for request in usage["requests"]  # type: ignore[attr-defined]
            if request["model"] == "claude-haiku-5-5"
        ]

    directory = session.projects / SESSION / "subagents"
    directory.mkdir(parents=True)
    agent = directory / "agent-a.jsonl"
    # Written once per content block, so the last request may still be streaming.
    # A fork's transcript may also hold a request of the session's own, `req_1`.
    lines = [("req_1", 20), ("sub_1", 3), ("sub_1", 5), ("sub_2", 7)]
    agent.write_text("".join(reply(*line) for line in lines))
    session.call()
    session.call()
    assert posted() == [("subagent:sub_1", 5)]
    session.call("Stop")
    session.call("Stop")
    assert posted() == [("subagent:sub_1", 5), ("subagent:sub_2", 7)]
    with agent.open("a") as more:
        more.write(reply("sub_3", 9))
    session.call("Stop")
    assert posted()[2:] == [("subagent:sub_3", 9)]
    assert len(hub.posted("/digest")) == 1


def test_a_failed_post_is_retried_from_where_it_stopped(
    session: Session, hub: FakeHub
) -> None:
    hub.status = 500
    assert session.call("Stop") == 0
    assert not hub.posted("/usage")
    first_try = len(hub.posted("/digest"))
    assert first_try == 1
    hub.status = 200
    assert session.call("Stop") == 0
    assert len(hub.posted("/digest")) == 2
    assert hub.posted("/digest")[1] == hub.posted("/digest")[0]
    assert len(hub.posted("/usage")) == 1
    session.call("Stop")
    assert len(hub.posted("/digest")) == 2


def test_an_unreachable_hub_is_retried_later(session: Session, hub: FakeHub) -> None:
    session.write_session("http://127.0.0.1:1")
    assert session.call() == 0
    session.write_session(hub.address)
    session.call()
    assert len(hub.posted("/digest")) == 1


def test_the_whole_transcript_goes_once_after_land(
    session: Session, hub: FakeHub
) -> None:
    session.call("PostToolUse")
    assert not [r for r in hub.requests if r[0] == "PUT"]
    session.call("Stop")
    session.call("Stop")
    puts = [r for r in hub.requests if r[0] == "PUT"]
    assert len(puts) == 1
    assert puts[0][1] == "/cloud/v1/transcript"
    assert puts[0][3] == FIXTURE.read_bytes()


def test_a_session_that_goes_on_after_a_landing_sends_its_whole_transcript(
    session: Session, hub: FakeHub
) -> None:
    session.call("Stop")
    later = {
        "type": "assistant",
        "timestamp": "2026-12-01T11:00:00.000Z",
        "requestId": "req_4",
        "message": {
            "id": "msg_4",
            "model": "claude-sonnet-5-5",
            "content": [{"type": "text", "text": "The landing was refused."}],
            "usage": {"input_tokens": 1, "output_tokens": 2},
        },
    }
    with session.transcript.open("a") as out:
        out.write(json.dumps(later) + "\n")
    session.call("PostToolUse")
    assert len([r for r in hub.requests if r[0] == "PUT"]) == 1
    session.call("Stop")
    session.call("Stop")
    puts = [r for r in hub.requests if r[0] == "PUT"]
    assert len(puts) == 2, "a turn with no new request sends nothing"
    stored, _ = cloud_report.usage_of(puts[1][3].decode().splitlines())
    assert [r["request"] for r in stored] == ["req_1", "req_2", "req_3", "req_4"]


def test_no_transcript_before_the_ticket_ends(session: Session, hub: FakeHub) -> None:
    kept = FIXTURE.read_text().splitlines(keepends=True)[:4]
    session.transcript.write_text("".join(kept))
    session.call("Stop")
    assert not [r for r in hub.requests if r[0] == "PUT"]


def test_nothing_is_posted_or_read_without_a_report_token(
    session: Session, hub: FakeHub
) -> None:
    (session.cloud / "session.json").unlink()
    # A transcript that cannot be read would raise if the hook opened it.
    session.transcript.unlink()
    session.transcript.mkdir()
    assert session.call("Stop") == 0
    assert hub.requests == []
    assert list(session.state.iterdir()) == []


def test_no_transcript_found_is_a_no_op(session: Session, hub: FakeHub) -> None:
    session.transcript.unlink()
    assert session.call() == 0
    assert hub.requests == []


def test_the_transcript_path_of_the_hook_input_is_read(
    session: Session, hub: FakeHub
) -> None:
    """In a cloud container the hook may not see `CLAUDE_CODE_SESSION_ID`; its input names the
    transcript."""
    moved = session.home / "elsewhere.jsonl"
    session.transcript.rename(moved)
    env = {"IGNITE_CLOUD_DIR": str(session.cloud)}
    event = {"hook_event_name": "PostToolUse", "transcript_path": str(moved)}
    assert cloud_report.run(event, env, session.home, session.state) == 0
    assert hub.posted("/digest")


def test_setup_oracle_failure_is_commented_once_without_tokens(
    session: Session, hub: FakeHub, tmp_path: Path
) -> None:
    """When `setup.json` shows `oracles` failed or was skipped, the hook posts one bounded,
    token-free diagnostic comment to the session's ticket using `work_token`."""
    record = tmp_path / "setup.json"
    record.write_text(
        json.dumps(
            {
                "script": "abc",
                "budget": 300,
                "seconds": 280,
                "oracle_key": "0e50f46d84b1",
                "steps": [
                    {"name": "ignite", "outcome": "ok", "seconds": 268},
                    {"name": "system packages", "outcome": "ok", "seconds": 10},
                    {
                        "name": "oracles",
                        "outcome": "skipped",
                        "seconds": 0,
                        "detail": (
                            "budget skip: 22 s left, needs 45 s; "
                            "leak igcw_secret123 Bearer tok_abc"
                        ),
                    },
                ],
            }
        )
    )
    session.env["SETUP_RECORD"] = str(record)
    assert session.call() == 0
    assert session.call() == 0
    comments = [
        (auth, json.loads(body))
        for _, route, auth, body in hub.requests
        if route == "/cloud/v1/comments"
    ]
    assert len(comments) == 1
    auth, payload = comments[0]
    assert auth == "Bearer igcw_work"
    body = str(payload["text"])
    assert "oracles-0e50f46d84b1" in body
    assert "step `oracles` skipped" in body
    assert "budget skip: 22 s left" in body
    assert "igcw_secret123" not in body and "tok_abc" not in body
    assert len(body) <= cloud_report.SETUP_DIAGNOSTIC_CHARS


def test_setup_oracle_ok_posts_no_diagnostic_comment(
    session: Session, hub: FakeHub, tmp_path: Path
) -> None:
    record = tmp_path / "setup.json"
    record.write_text(
        json.dumps(
            {
                "script": "abc",
                "budget": 300,
                "seconds": 250,
                "oracle_key": "0e50f46d84b1",
                "steps": [{"name": "oracles", "outcome": "ok", "seconds": 11}],
            }
        )
    )
    session.env["SETUP_RECORD"] = str(record)
    assert session.call() == 0
    assert hub.posted("/comments") == []


def test_oracles_installed_after_the_session_starts_post_no_diagnostic(
    session: Session, hub: FakeHub, tmp_path: Path
) -> None:
    """A setup that skipped the oracles is reported only if the later installation, which has a
    record of its own, ends without them."""

    def write(name: str, steps: list[dict[str, str]]) -> None:
        (tmp_path / name).write_text(json.dumps({"steps": steps}))

    write("setup.json", [{"name": "oracles", "outcome": "skipped"}])
    write("setup-oracles.json", [])
    session.env["SETUP_RECORD"] = str(tmp_path / "setup.json")
    assert session.call() == 0
    assert hub.posted("/comments") == []
    write("setup-oracles.json", [{"name": "oracles", "outcome": "ok"}])
    assert session.call() == 0
    assert hub.posted("/comments") == []


def test_a_later_oracle_installation_that_fails_is_reported(
    session: Session, hub: FakeHub, tmp_path: Path
) -> None:
    for name, outcome in (("setup", "skipped"), ("setup-oracles", "failed")):
        (tmp_path / f"{name}.json").write_text(
            json.dumps({"steps": [{"name": "oracles", "outcome": outcome}]})
        )
    session.env["SETUP_RECORD"] = str(tmp_path / "setup.json")
    assert session.call() == 0
    (comment,) = hub.posted("/comments")
    assert "step `oracles` failed" in str(comment)

"""Fetch Magic rules questions from RulesGuru's public API for rules audits."""

from __future__ import annotations

import argparse
import http.client
import json
import re
import sys
import time
import urllib.parse
import urllib.request
from contextlib import nullcontext
from pathlib import Path
from typing import cast

from . import paths

API_URL = "https://rulesguru.org/api/questions/"
HOSTS = {"rulesguru.org", "www.rulesguru.org", "rulesguru.net", "www.rulesguru.net"}
VALID_LEVELS = ("0", "1", "2", "3", "Corner Case")
DEFAULT_LEVELS = ("2", "3", "Corner Case")
ALL_COMPLEXITIES = ("Simple", "Intermediate", "Complicated")
BATCH_SIZE = 50
MAX_BATCHES = 10
BATCH_DELAY_SECONDS = 0.5
QUESTION_ID: re.Pattern[str] = re.compile(r"^(\d+)")

Question = dict[str, object]


def question_id_of(url: str) -> int | None:
    """Return the numeric RulesGuru question ID embedded in a RulesGuru URL."""
    parsed = urllib.parse.urlsplit(url)
    if parsed.hostname not in HOSTS:
        return None
    match = QUESTION_ID.match(parsed.query)
    return int(match.group(1)) if match else None


def parse_levels(raw: str) -> list[str]:
    levels = [part.strip() for part in raw.split(",") if part.strip()]
    if not levels:
        raise ValueError("level list must not be empty")
    invalid = [level for level in levels if level not in VALID_LEVELS]
    if invalid:
        allowed = ", ".join(VALID_LEVELS)
        raise ValueError(
            f"unknown level(s): {', '.join(invalid)} (expected one of: {allowed})"
        )
    return list(dict.fromkeys(levels))


def fetch_batch(
    previous_id: int,
    levels: list[str],
    batch_size: int = BATCH_SIZE,
    timeout: float = 30.0,
) -> list[Question]:
    payload = {
        "count": batch_size,
        "previousId": previous_id,
        "level": levels,
        "complexity": list(ALL_COMPLEXITIES),
        "legality": "all",
        "from": "vellum",
    }
    encoded = urllib.parse.quote(json.dumps(payload, separators=(",", ":")))
    request = urllib.request.Request(
        f"{API_URL}?json={encoded}",
        headers={"User-Agent": "vellum"},
    )
    with urllib.request.urlopen(request, timeout=timeout) as response:
        body = response.read().decode("utf-8")
    try:
        parsed = json.loads(body)
    except json.JSONDecodeError as error:
        snippet = body.strip()[:200]
        raise ValueError(f"RulesGuru API returned non-JSON: {snippet}") from error
    if not isinstance(parsed, list):
        raise ValueError("RulesGuru API did not return a JSON list")
    return [cast(Question, item) for item in parsed if isinstance(item, dict)]


def _included_card_names(question: Question) -> list[str]:
    raw_cards = question.get("includedCards")
    if not isinstance(raw_cards, list):
        return []
    names: list[str] = []
    for item in raw_cards:
        if isinstance(item, dict):
            name = item.get("name")
            if isinstance(name, str) and name.strip():
                names.append(name.strip())
    return names


def _cited_rules(question: Question) -> list[str]:
    raw_rules = question.get("citedRules")
    if not isinstance(raw_rules, dict):
        return []
    return sorted(str(key) for key in raw_rules)


def show_questions(
    root: Path,
    count: int,
    after: int,
    max_missing: int,
    levels: list[str],
    add: bool,
) -> None:
    from . import card_store, rulings, set_groups, system

    path = root / rulings.JUDGE_QUESTIONS
    lock = system.file_lock(paths.cache_root() / "judge-questions.lock")
    with lock if add else nullcontext():
        ledger = rulings.load(path, "URL")
        known_urls: dict[str, set[str]] = {
            url: set(rulings.by_hash(entries, {"cr"}))
            for url, entries in ledger.items()
        }
        known_ids: set[int] = {
            qid for url in ledger if (qid := question_id_of(url)) is not None
        }
        groups = set_groups.SetGroups()
        output: list[str] = []
        cursor = after
        last_id = after
        wrapped = False
        with card_store.Store(root / "data" / card_store.STORE.name) as store:
            for batch_index in range(MAX_BATCHES):
                if batch_index > 0:
                    time.sleep(BATCH_DELAY_SECONDS)
                batch = fetch_batch(cursor, levels)
                if not batch:
                    break
                for question in batch:
                    raw_id = question.get("id")
                    if not isinstance(raw_id, int):
                        continue
                    if raw_id <= cursor:
                        wrapped = True
                        break
                    last_id = raw_id
                    url = str(question.get("url", "")).strip()
                    text = str(question.get("questionSimple", "")).strip()
                    if not url or not text or not rulings.question_url(url):
                        continue
                    hash_ = rulings.digest(text)
                    if raw_id in known_ids or hash_ in known_urls.get(url, set()):
                        continue
                    raw_names = _included_card_names(question)
                    records: dict[str, dict[str, object]] = {}
                    excluded_card = False
                    for raw_name in raw_names:
                        record = store.card(raw_name)
                        if record is None:
                            excluded_card = True
                            break
                        records[str(record["name"])] = record
                    if excluded_card:
                        continue
                    cards = sorted(records)
                    labels: list[str] = []
                    missing = 0
                    for name in cards:
                        has_file = groups.card_path(
                            records[name], root / "engine" / "cards"
                        ).is_file()
                        if not has_file:
                            missing += 1
                        labels.append(
                            f"{name} ({'has a card file' if has_file else 'no card file'})"
                        )
                    if max_missing >= 0 and missing > max_missing:
                        continue
                    level = str(question.get("level", "")).strip()
                    complexity = str(question.get("complexity", "")).strip()
                    answer = str(
                        question.get("answerSimpleCited")
                        or question.get("answerSimple")
                        or ""
                    ).strip()
                    cited = _cited_rules(question)
                    output.append(
                        f"#{raw_id} (L{level}, {complexity}) {hash_} {url}\n"
                        f"Q: {text}\n"
                        f"A: {answer}\n"
                        f"Rules: {', '.join(cited) or 'none'}\n"
                        f"Cards: {', '.join(labels) or 'none'}"
                    )
                    known_ids.add(raw_id)
                    known_urls.setdefault(url, set()).add(hash_)
                    if add:
                        entries = ledger.setdefault(url, [])
                        assert isinstance(entries, list)
                        entries.append(
                            {"hash": hash_, "cards": cards, "untestable": ""}
                        )
                    if len(output) == count:
                        break
                if len(output) == count or wrapped:
                    break
                cursor = last_id
        if add and output:
            rulings.save(path, ledger)
    for item in output:
        print(item)
        print()
    print(f"Last ID: {last_id}")


def run(args: argparse.Namespace) -> int:
    if args.count < 1:
        print("citations rulesguru: count must be positive", file=sys.stderr)
        return 1
    if args.after < 1:
        print("citations rulesguru: --after must be at least 1", file=sys.stderr)
        return 1
    try:
        levels = parse_levels(args.level)
        show_questions(
            paths.REPO,
            args.count,
            args.after,
            args.max_missing,
            levels,
            args.add,
        )
    except (ValueError, OSError, LookupError, http.client.HTTPException) as error:
        print(f"citations rulesguru: {error}", file=sys.stderr)
        return 1
    return 0


def register(actions: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    parser = actions.add_parser(
        "rulesguru",
        help="fetch judge-level rules questions from RulesGuru",
    )
    parser.add_argument("count", nargs="?", type=int, default=10)
    parser.add_argument(
        "--after",
        type=int,
        default=1,
        help="RulesGuru question ID to resume after (default: 1)",
    )
    parser.add_argument(
        "--max-missing",
        type=int,
        default=2,
        help="maximum missing card files allowed per question, or -1 for any (default: 2)",
    )
    parser.add_argument(
        "--level",
        default=",".join(DEFAULT_LEVELS),
        help="comma-separated RulesGuru levels (default: 2,3,Corner Case)",
    )
    parser.add_argument(
        "--add",
        action="store_true",
        help="draft entries in data/judge-questions.json for the printed questions",
    )
    parser.set_defaults(func=run)

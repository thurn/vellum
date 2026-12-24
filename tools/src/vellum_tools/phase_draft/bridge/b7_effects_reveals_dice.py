"""Hand reveals and die rolls whose Phase nodes omit details from the Oracle text."""

from __future__ import annotations

import re

from ...render_diff import Context, strip_reminder_text
from ..build import Build, Target
from ..compose import ability
from ..effects import effect, targeted
from ..node import Node, Unsupported, fixed, items, node_kind, tag
from ..registry import EFFECTS, FOLDS
from ..targets import filter_of, target

HAND: re.Pattern[str] = re.compile(
    r"\b(?:(?P<reveal>target opponent|target player|that player) reveals their hand"
    r"|look at (?P<look>target opponent|target player|that player|its controller)'s hand)\b",
    re.IGNORECASE,
)
PARTIAL_HAND: re.Pattern[str] = re.compile(
    r"\breveals? [^.]+ cards? from (?:their|your) hand\b", re.I
)
RANDOM: re.Pattern[str] = re.compile(r"\bat random\b", re.I)
WHEN_YOU_DO: re.Pattern[str] = re.compile(r"\bwhen you do\b", re.I)
CHOOSE_CARD = r"\. You choose (?:a|an)(?: (?P<quality>[^.]+?))? card from it"
CHOOSE_DISCARD: re.Pattern[str] = re.compile(
    CHOOSE_CARD + r"\.(?: That player discards that card\.(?= |$)|$)", re.I
)
CHOOSE_EXILE: re.Pattern[str] = re.compile(
    CHOOSE_CARD + r"(?:\. Exile| and exile) that card\.(?= |$)", re.I
)
HAND_TARGETS = {
    "target opponent": "Typed",
    "target player": "Player",
    "that player": "TriggeringPlayer",
    "its controller": "ParentTargetController",
}
ANY = {"type": "Any"}

DIE_SIDES = (4, 6, 8, 10, 12, 20)
ROLL_TEXT: re.Pattern[str] = re.compile(
    r"\broll (?:a d(?P<sides>[0-9]+)|a (?P<word>four|six|eight|ten|twelve|twenty)-sided die)"
    r"(?=\.| and |$)",
    re.I,
)
DIE_WORDS: dict[str, int] = dict(
    zip(("four", "six", "eight", "ten", "twelve", "twenty"), DIE_SIDES)
)
ROW_TEXT: re.Pattern[str] = re.compile(r"([0-9]+)(?:[—–-]([0-9]+))? \| (.+)")
TOKEN_RESULT_TEXT: re.Pattern[str] = re.compile(
    r"(?:\. (?:You )?| and )create a number of (?P<name>[A-Za-z]+) tokens equal to the result\.(?= |$)",
    re.I,
)
TOKEN_EXPRESSION: re.Pattern[str] = re.compile(
    r"create_tokens\(you\(\), (&[A-Z0-9_]+), 1\)"
)
ROLL_COUNT = {"type": "Ref", "qty": {"type": "Variable", "name": "the result"}}


# What may follow the reveal's sentence: a draw, which the next link says. Any other
# sentence may say something that Phase's next link drops, such as what is counted.
AFTER_REVEAL: re.Pattern[str] = re.compile(
    r"\.?(?:\s+Draw a card(?: at the beginning of the next turn's upkeep)?\.)?"
)


def reject(kind: str) -> Unsupported:
    return Unsupported(f"{kind}: unsupported shape or wording", kind)


def description(build: Build) -> str:
    return strip_reminder_text(build.description, Context(())).strip()


def hand(code: Node, build: Build, text: str) -> tuple[re.Match[str], Target, object]:
    if not text:
        raise reject("effect:RevealHand.description")
    if WHEN_YOU_DO.search(text):
        raise reject("effect:RevealHand.when_you_do")
    who = code.take("target")
    kind = tag(who)
    if kind == "Any":
        raise reject("effect:RevealHand.target:Any")
    if PARTIAL_HAND.search(text) or code.take("count") is not None:
        raise reject("effect:RevealHand.count")
    if RANDOM.search(text):
        raise reject("effect:RevealHand.random")
    matches = list(HAND.finditer(text))
    if len(matches) != 1:
        raise reject("effect:RevealHand.description")
    match = matches[0]
    code.expect("reveal", bool(match["reveal"]))
    player = (match["reveal"] or match["look"]).lower()
    if kind != HAND_TARGETS[player]:
        raise reject(f"effect:RevealHand.target:{kind}")
    if player in ("that player", "its controller"):
        if player == "its controller" and len(build.targets) != 1:
            raise reject("effect:RevealHand.target:ParentTargetController")
        code_target = Node(who, "target")
        code_target.take("type")
        code_target.finish()
        subject = Target(
            players="that_player()" if player == "that player" else "its_controller()"
        )
    else:
        subject = target(who, build)
        expected = "opponent" if player == "target opponent" else "player"
        if subject != Target(
            f"TargetSpec::{expected}()", players="target_player()", kind="Player"
        ):
            raise reject(f"effect:RevealHand.target:{kind}")
    filtering = code.take("card_filter")
    code.finish()
    return match, subject, filtering


def reveal_hand(code: Node, build: Build) -> str:
    text = description(build)
    match, subject, filtering = hand(code, build, text)
    if build.scope.duration is not None or filtering not in (ANY, {"type": "None"}):
        raise reject("effect:RevealHand.card_filter")
    if not AFTER_REVEAL.fullmatch(text[match.end() :]):
        raise reject("effect:RevealHand.description")
    cards = f"hand_of(&{subject.players})"
    expression = f"reveal({cards})" if match["reveal"] else f"look_at(you(), {cards})"
    return targeted(build, subject, expression)


def chosen_filter(value: object, quality: str, build: Build) -> str:
    if value == ANY and not quality:
        return "Filter::Any"
    node = Node(value, "effect:RevealHand.card_filter")
    kind = node.take("type")
    if kind != "Typed":
        raise reject(node_kind("effect:RevealHand.card_filter", kind))
    types = items(node.take("type_filters"))
    if types and types[0] == "Card":
        types = types[1:]
    if (
        node.fields.get("controller") is None
        and node.fields.get("properties", []) == []
    ):
        if types == [{"Non": "Land"}] and quality == "nonland":
            node.expect("controller", None)
            node.expect("properties", [])
            node.finish()
            return "nonland()"
        if (
            types == [{"Non": "Creature"}, {"Non": "Land"}]
            and quality == "noncreature, nonland"
        ):
            node.expect("controller", None)
            node.expect("properties", [])
            node.finish()
            return "Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND)))"
    node.fields["type_filters"] = types
    expression = filter_of(node, build)
    node.finish()
    # Phase sometimes supplies an unqualified filter for a qualified chooser.
    card_type = types[0] if len(types) == 1 else None
    if not isinstance(card_type, str) or card_type.lower() != quality:
        raise reject("effect:RevealHand.chooser")
    return expression


def plain_link(node: Node, kind: str = "Spell") -> tuple[Node, object, object]:
    """Read the envelope of an unconditional instruction folded by this module."""
    node.expect("kind", kind, required=True)
    for key in ("optional", "optional_targeting", "sorcery_speed", "forward_result"):
        node.expect(key, False)
    for key in ("target_prompt", "condition", "cost"):
        node.expect(key, None)
    node.expect("description", None)
    body = Node(node.take("effect"), "effect")
    duration = node.take("duration")
    child = node.take("sub_ability")
    node.finish()
    return body, duration, child


def continuation(child: object, build: Build, text: str) -> tuple[str, ...]:
    if child is None and not text:
        return ()
    if child is None or not text:
        raise reject("ability.sub_ability")
    build.description = text
    targets = len(build.targets)
    result = ability(child, build, parent=True)
    if len(build.targets) != targets:
        raise reject("ability.sub_ability.target")
    return result.effects


def choose_from_hand(chain: list[Node], build: Build, *, exile: bool) -> str | None:
    head = chain[0]
    code = Node(head.fields["effect"], "effect")
    if code.take("type") != "RevealHand" or len(chain) < 2:
        return None
    next_effect = Node(chain[1].fields.get("effect"), "effect")
    if next_effect.fields.get("type") != ("ChangeZone" if exile else "Discard"):
        return None
    if exile and next_effect.fields.get("destination") != "Exile":
        return None

    text = description(build)
    match, subject, filtering = hand(code, build, text)
    if head.take("duration") is not None or not match["reveal"]:
        raise reject("effect:RevealHand.description")
    head.take("effect")
    head.finish()
    move, duration, child = plain_link(chain[1])
    move.take("type")
    if exile:
        if duration is not None:
            raise reject("effect:RevealHand.exile_duration")
        move.expect("destination", "Exile", required=True)
        move.expect("target", {"type": "ParentTarget"}, required=True)
        move.expect("origin", None)
        for flag in (
            "owner_library",
            "enter_transformed",
            "under_your_control",
            "enter_tapped",
            "enters_attacking",
        ):
            move.expect(flag, False)
        movement = "exile(those())"
    else:
        if duration is not None:
            raise reject("effect:RevealHand.discard_duration")
        # Phase's discard uses Player even when "that player" refers to a target opponent.
        move.expect("target", {"type": "Player"}, required=True)
        if fixed(move.take("count")) != 1:
            raise reject("effect:RevealHand.discard_count")
        movement = "discard_cards(those())"
    move.finish()

    chooser = (CHOOSE_EXILE if exile else CHOOSE_DISCARD).match(text, match.end())
    if chooser is None:
        raise reject("effect:RevealHand.chooser")
    filter_code = chosen_filter(filtering, (chooser["quality"] or "").lower(), build)
    if subject.spec:
        build.add_target(subject.spec)
    player = subject.players
    following = continuation(child, build, text[chooser.end() :].strip())
    effects = (
        f"reveal(hand_of(&{player}))",
        f"choose(you(), cards_in(Zone::Hand, &{player}, {filter_code}), Prompt::new(Purpose::Choose).most(1))",
        movement,
        *following,
    )
    return f"sequence(&[{', '.join(effects)}])"


def reveal_then_discard(chain: list[Node], build: Build) -> str | None:
    return choose_from_hand(chain, build, exile=False)


def reveal_then_exile(chain: list[Node], build: Build) -> str | None:
    return choose_from_hand(chain, build, exile=True)


def die_table(rows: list[object], sides: int) -> list[tuple[int, int, object]]:
    ranges: list[tuple[int, int, object]] = []
    next_result = 1
    for value in rows:
        row = Node(value, "effect:RollDie.results")
        low, high = row.take("min"), row.take("max")
        if (
            type(low) is not int
            or type(high) is not int
            or not low == next_result <= high <= sides
        ):
            raise reject("effect:RollDie.results")
        ranges.append((low, high, row.take("effect")))
        row.finish()
        next_result = high + 1
    if ranges and next_result != sides + 1:
        raise reject("effect:RollDie.results")
    return ranges


def row_descriptions(text: str, build: Build) -> dict[tuple[int, int], str]:
    """Some Phase roll descriptions stop before the table, and the rows omit their text."""
    lines = text.splitlines()
    if len(lines) == 1:
        for index, line in enumerate(build.oracle_lines):
            if line.casefold().endswith(text.casefold()):
                lines = build.oracle_lines[index:]
                break
    descriptions: dict[tuple[int, int], str] = {}
    for line in lines[1:]:
        row = ROW_TEXT.fullmatch(line)
        if row is None:
            if " | " in line:
                raise reject("effect:RollDie.results")
            break
        bounds = (int(row[1]), int(row[2] or row[1]))
        if bounds in descriptions:
            raise reject("effect:RollDie.results")
        descriptions[bounds] = row[3]
    return descriptions


def die_row(raw: object, text: str, build: Build) -> str:
    child = raw
    while child is not None:
        node = Node(child, "effect:Spell")
        node.expect("kind", "Spell", required=True)
        node.expect("optional", False)
        child = node.take("sub_ability")
    build.description = text
    targets = len(build.targets)
    result = ability(raw, build, parent=True)
    if len(build.targets) != targets:
        raise reject("effect:RollDie.results.target")
    return ", ".join(result.effects)


def roll(code: Node, build: Build, *, has_followup: bool = False) -> str:
    sides = code.take("sides")
    if type(sides) is not int or sides not in DIE_SIDES:
        raise reject("effect:RollDie.sides")
    rows = die_table(items(code.take("results")), sides)
    text = description(build)
    if WHEN_YOU_DO.search(text):
        raise reject("effect:RollDie.when_you_do")
    match = ROLL_TEXT.search(text)
    if (
        match is None
        or (int(match["sides"]) if match["sides"] else DIE_WORDS[match["word"].lower()])
        != sides
    ):
        raise reject("effect:RollDie.description")
    if not rows and not has_followup and text[match.end() :] not in ("", "."):
        raise reject("effect:RollDie.followup")
    texts = row_descriptions(text, build) if rows else {}
    if texts and texts.keys() != {(low, high) for low, high, _ in rows}:
        raise reject("effect:RollDie.results")
    saved_description, scope = build.description, build.scope
    try:
        rendered = [
            f"row({low}, {high}, &[{die_row(body, texts.get((low, high), text), build)}])"
            for low, high, body in rows
        ]
    finally:
        build.description = saved_description
        build.scope = scope
    return f"Effect::roll_d({sides}, &[{', '.join(rendered)}])"


def roll_die(code: Node, build: Build) -> str:
    if build.scope.duration is not None:
        raise reject("effect:RollDie.duration")
    return roll(code, build)


def roll_then_create(chain: list[Node], build: Build) -> str | None:
    head = chain[0]
    body = Node(head.fields["effect"], "effect")
    if body.take("type") != "RollDie" or body.fields.get("results") != []:
        return None
    text = description(build)
    if WHEN_YOU_DO.search(text):
        raise reject("effect:RollDie.when_you_do")
    wording = ROLL_TEXT.search(text)
    sentence = TOKEN_RESULT_TEXT.match(text, wording.end()) if wording else None
    if sentence is None:
        return None
    if len(chain) < 2:
        raise reject("effect:RollDie.followup")
    head.expect("duration", None)
    rolled = roll(body, build, has_followup=True)
    body.finish()
    next_link = chain[1]
    kind = "Activated" if next_link.fields.get("kind") == "Activated" else "Spell"
    token, duration, child = plain_link(next_link, kind)
    token.expect("type", "Token", required=True)
    token.expect("count", ROLL_COUNT, required=True)
    if str(token.fields.get("name")).casefold() != sentence["name"].casefold():
        raise reject("effect:RollDie.followup")
    # Let the token reader validate the token and record its import and definition.
    # It accepts fixed counts, so use a single token and replace that count in its output.
    token.fields.update(type="Token", count={"type": "Fixed", "value": 1})
    expression = effect(token, build, duration)
    created = TOKEN_EXPRESSION.fullmatch(expression)
    if created is None or duration is not None:
        raise reject("effect:RollDie.followup")
    count = (
        f"Effect::CreateTokens {{ player: you(), token: {created[1]}, "
        "count: Amount::ThatMany, arrival: Arrival::NONE }"
    )
    following = continuation(child, build, text[sentence.end() :].strip())
    return f"sequence(&[{', '.join((rolled, count, *following))}])"


EFFECTS.register("RevealHand", reveal_hand)
EFFECTS.register("RollDie", roll_die)
FOLDS.add(reveal_then_discard)
FOLDS.add(reveal_then_exile)
FOLDS.add(roll_then_create)

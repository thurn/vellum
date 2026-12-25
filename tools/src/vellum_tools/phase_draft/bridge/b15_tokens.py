"""Tokens that the card store has no record for, and several different tokens from one
instruction.

- The earlier readers take a token's printed face from a record that the card store links to
  the card. Many older cards link none ("create a 1/1 white Tribble"), or link one whose
  name or colors are not the ones the card says today. A card's effect defines the token's
  characteristics (CR 111.3), so this module writes the face from Phase's fields, which the
  creating sentence must say too, with `unprinted_token`. A store record with the same
  characteristics would give the same face, since a face holds nothing else.
- A sentence after the creating one that gives the token its abilities ("It has flying and
  "..."", "The tokens have "..."") says the same as "with".
- "Create a Cat, a Bird, and an Ox" (`additional_members`) is a sequence of creations when
  nothing later reads them together.

This module runs only when the earlier readers refuse, so a token that already reads is
written as before.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import amount
from ..build import Build
from ..node import COLORS, Json, Node, Unsupported, tag
from ..registry import EFFECTS, Reader
from ..subtypes import subtype_variants
from . import b5_arrival, b14_tokens

KIND = "effect:Token.record"
MEMBERS = "effect.additional_members"

CORE: tuple[str, ...] = ("Artifact", "Creature", "Enchantment", "Land")
COLOR_ORDER: tuple[str, ...] = ("White", "Blue", "Black", "Red", "Green")
# 'token. It has flying and "..."' and 'tokens. The tokens have "..."'.
LATER_SENTENCE: re.Pattern[str] = re.compile(
    r'(\btokens?\b[^."“]*)\. (?:It has|They have|The tokens? (?:has|have))'
    r'(?= [^."“]*["“])'
)
# The comma that American punctuation puts inside a quotation that another one follows.
INNER_COMMA: re.Pattern[str] = re.compile(r',(["”])(?=,? )')
# "with defender named Kelp": the name follows the keywords.
LATE_NAME: re.Pattern[str] = re.compile(
    r"\b(tokens?) (with [a-z]+(?:(?:, and |, | and )[a-z]+)*) (named [A-Z][\w'-]*)"
)
NUMBER = "(?:a|an|one|two|three|four|five|six|seven|eight|nine|ten|X)"
# Where one token of a list of different tokens ends and the next begins.
NEXT_MEMBER: re.Pattern[str] = re.compile(
    rf"(?:,? and |, )(?={NUMBER} (?:\d+/\d+|X/X|legendary|tapped|colorless"
    r"|white|blue|black|red|green)\b)"
)
CREATING_LIST: re.Pattern[str] = re.compile(
    rf"\bcreates? (?P<list>{NUMBER} [^.\"“]*?\btokens?\b[^.\"“]*)\.", re.I
)
# Refusals that stand: a printed record that contradicts the quoted ability, and two
# records that fit, both of which say that what Phase reads is in doubt.
IN_DOUBT: re.Pattern[str] = re.compile(
    r"differs from the record's text|\b(?:[2-9]|[1-9][0-9]+) store records match"
)
# Words that read the listed tokens together, which a sequence of creations cannot.
READ_TOGETHER: re.Pattern[str] = re.compile(r"\b(?:them|they|those|each of)\b", re.I)
# Phase's scope and counter kind of a number of tokens, with its `Amount`; no kind counts
# the opponents themselves.
COUNTS: tuple[tuple[str, str | None, str], ...] = (
    (
        "Opponents",
        None,
        "Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[]))",
    ),
    (
        "Controller",
        "Experience",
        "Amount::PlayerCounters(Players::You, CounterKind::Experience)",
    ),
    (
        "Opponents",
        "Poison",
        "Amount::PlayerCounters(Players::EachOpponent, CounterKind::Poison)",
    ),
)


def reject(reason: str, kind: str = KIND) -> Unsupported:
    return Unsupported(f"Token: {reason}", kind)


def flags(kind: str, words: list[str]) -> str:
    """ "Types::ARTIFACT.union(Types::CREATURE)" for the words of one kind of flag."""
    first, *rest = [f"{kind}::{word.upper()}" for word in words]
    return first + "".join(f".union({word})" for word in rest)


def granted(code: Node, phrase: b14_tokens.Phrase, build: Build) -> list[str]:
    """As `b14_tokens.granted`, and one quotation that Phase reports as several static
    abilities, each under the quoted text: "can't block or be blocked by ..." is two."""
    entries = code.fields.get("static_abilities")
    if isinstance(entries, list) and len(phrase.quoted) == 1:
        listed = cast(list[object], entries)
        texts = {
            str(cast(Json, e).get("description")) if isinstance(e, dict) else ""
            for e in listed
        }
        if len(listed) > 1 and len(texts) == 1 and texts != {"None"}:
            phrase = b14_tokens.Phrase(phrase.keywords, phrase.quoted * len(listed))
    return b14_tokens.granted(code, phrase, build)


def sentence_static(code: Node, name: str, build: Build) -> str:
    """The card-local static of the token, with the face that its sentence gives it."""
    listed = code.take("keywords", [])
    if not isinstance(listed, list):
        raise reject("keywords", b14_tokens.KEYWORD_KIND)
    words = [b14_tokens.phase_word(value) for value in cast(list[object], listed)]
    phrase = b14_tokens.noun_phrase(code, name, cast(list[object], listed), build)
    if sorted(words) != sorted(phrase.keywords):
        raise reject(
            "Phase's keywords differ from the description's", b14_tokens.KEYWORD_KIND
        )
    types = code.take("types")
    colors = code.take("colors", [])
    supertypes = code.take("supertypes", [])
    if not all(isinstance(v, list) for v in (types, colors, supertypes)):
        raise reject("types or colors")
    kinds = cast(list[str], types)
    core = [t for t in CORE if t in kinds]
    subtypes = [t for t in kinds if t not in CORE]
    supers = cast(list[str], supertypes)
    if not core or supers not in ([], ["Legendary"]):
        raise reject("types or supertypes")
    # "a Mutavault token" or "a Gingerbrute token" names a token whose characteristics
    # the sentence does not give.
    said = build.description.casefold()
    for word in [*core, *supers]:
        if not re.search(rf"\b{word.casefold()}\b", said):
            raise reject(f"the description does not say {word!r}")
    if any(c not in COLORS for c in cast(list[object], colors)):
        raise reject("colors")
    variants = subtype_variants()
    if any(t not in variants for t in subtypes):
        raise reject("an unknown subtype")
    power = code.take("power")
    toughness = code.take("toughness")
    stats = "None"
    if "Creature" in core or "Vehicle" in subtypes:
        # An X/X token's face holds zeros, as the store's "*" does.
        sizes = [b5_arrival.fixed_stat(v) for v in (power, toughness)]
        numbers = [0 if v == "*" else int(v) for v in sizes if v is not None]
        if len(numbers) != 2 or max(numbers) > 127:
            raise reject("no power and toughness", "effect:Token.power")
        stats = f"Some(({numbers[0]}, {numbers[1]}))"
    elif any(v not in (None, b5_arrival.ZERO) for v in (power, toughness)):
        raise reject("a size on a noncreature token", "effect:Token.power")

    keywords, abilities = b14_tokens.keyword_parts(words)
    abilities += granted(code, phrase, build)
    # CR 111.4: a token with no name of its own is named by its subtypes and "Token".
    token_name = f"{name} Token" if name == " ".join(subtypes) else name
    literal = token_name.replace("\\", "\\\\").replace('"', '\\"')
    spelled = ", ".join(f"Subtype::{variants[t]}" for t in subtypes)
    lineage = f"Subtypes::of(&[{spelled}])" if subtypes else "Subtypes::NONE"
    if "changeling" in words:
        lineage = f"Subtypes::every(Types::CREATURE).union({lineage})"
    ordered = sorted(cast(list[str], colors), key=COLOR_ORDER.index)
    face = "unprinted_token({})".format(
        ", ".join(
            (
                f'"{literal}"',
                flags("Supertypes", supers) if supers else "Supertypes::NONE",
                flags("Types", core),
                lineage,
                flags("Colors", ordered) if ordered else "Colors::NONE",
                stats,
            )
        )
    )
    if keywords:
        face += f".keywords({flags('Keywords', keywords)})"
    if abilities:
        face += f".abilities(&[{', '.join(abilities)}])"

    base = re.sub(r"\W+", "_", name).strip("_").upper()
    body = f": CardDef = {face}.card();"
    static = base
    for number in range(2, 6):
        held = [d for d in build.statics if d.startswith(f"static {static}:")]
        if not held or held == [f"static {static}{body}"]:
            break
        static = f"{base}_{number}"
    if f"static {static}{body}" not in build.statics:
        build.statics.append(f"static {static}{body}")
    return static


def is_sized(code: Node, build: Build) -> bool:
    power = code.fields.get("power")
    return (
        tag(power) == "Quantity"
        and power == code.fields.get("toughness")
        and "X/X" in build.description
    )


def sized(code: Node, build: Build) -> str:
    """ "Create an X/X colorless Shapeshifter creature token with changeling": a sized
    token whose face has rules text of its own."""
    name = code.take("name")
    if not isinstance(name, str) or code.fields.get("static_abilities"):
        raise reject("a sized token with another ability", "effect:Token.power@ability")
    stat = Node(code.fields["power"], "Token.power")
    stat.take("type")
    size = amount(stat.take("value"), build)
    stat.finish()
    code.fields["power"] = code.fields["toughness"] = "*"
    static = sentence_static(code, name, build)
    declared = next(
        i for i, d in enumerate(build.statics) if d.startswith(f"static {static}:")
    )
    build.statics[declared] = with_ability(build.statics[declared])
    count = amount(code.take("count"), build)
    if b5_arrival.flag(code, "tapped") or b5_arrival.flag(code, "enters_attacking"):
        raise reject(
            "a sized token that arrives tapped or attacking",
            "effect:Token.power@arrival",
        )
    player = b5_arrival.owner(code.take("owner"), build)
    build.creating.append(f"&{static}")
    build.uses.add("use vellum_card::SizedTokens;")
    build.statics.append(
        f"static SIZED_{static}: SizedTokens = SizedTokens {{ player: {player}, "
        f"token: &{static}, count: {count}, size: {size} }};"
    )
    return f"Effect::CreateSizedTokens(&SIZED_{static})"


def with_ability(declaration: str) -> str:
    """The token's declaration with the ability that reads its size."""
    head, tail = declaration.rsplit(".card();", 1)
    listed = ".abilities(&["
    if listed in head:
        return (
            head.replace(listed, f"{listed}Ability::sized_by_x(), ") + ".card();" + tail
        )
    return f"{head}{listed}Ability::sized_by_x()]).card();{tail}"


def clause_member(value: object, build: Build) -> str:
    node = Node(value, "Token.additional_members")
    if node.take("type") != "Token":
        raise reject("a member that is no token", MEMBERS)
    expression = EFFECTS.reader("Token")(node, build)
    node.finish()
    return expression


def members(code: Node, build: Build) -> str:
    """Each token of a list of different tokens, created in the order listed."""
    others = code.take("additional_members")
    printed = build.description
    listed = list(CREATING_LIST.finditer(printed))
    if not isinstance(others, list) or len(listed) != 1:
        raise reject("no one list of tokens", MEMBERS)
    if READ_TOGETHER.search(printed):
        raise reject("the tokens are read together", f"{MEMBERS}@read")
    items = NEXT_MEMBER.split(listed[0]["list"])
    values: list[object] = [
        {"type": "Token", **code.fields},
        *cast(list[object], others),
    ]
    code.fields.clear()
    if len(items) != len(values):
        raise reject("the description lists another number of tokens", MEMBERS)
    expressions: list[str] = []
    for item, value in zip(items, values, strict=True):
        if not isinstance(value, dict) or cast(Json, value).get("owner") != {
            "type": "Controller"
        }:
            raise reject("another player's token", MEMBERS)
        build.description = f"Create {item}."
        try:
            expressions.append(clause_member(cast(object, value), build))
        finally:
            build.description = printed
    return f"sequence(&[{', '.join(expressions)}])"


token_before: Reader = EFFECTS.reader("Token")


def counted(value: object, build: Build) -> str:
    """The number of tokens: "for each opponent you have", "for each poison counter your
    opponents have" or "for each experience counter you have", or any other amount."""
    for players, kind, expression in COUNTS:
        qty: dict[str, object] = {
            "type": "PlayerCount",
            "filter": {"type": "Opponent"},
        }
        if kind is not None:
            qty = {"type": "PlayerCounter", "kind": kind, "scope": players}
        if value == {"type": "Ref", "qty": qty}:
            return expression
    return amount(value, build)


def described(code: Node, build: Build) -> str:
    """The token, from the sentence that creates it."""
    printed = build.description
    build.description = LATE_NAME.sub(
        r"\1 \3 \2",
        LATER_SENTENCE.sub(r"\1 with", INNER_COMMA.sub(r"\1,", printed)),
    )
    try:
        if is_sized(code, build):
            return sized(code, build)
        return b14_tokens.create(code, build, sentence_static, counted)
    finally:
        build.description = printed


def token(code: Node, build: Build) -> str:
    """The earlier readers' expression, or else this module's. A refusal is theirs, so
    that a shape neither reads keeps its node kind."""
    if code.fields.get("additional_members"):
        return members(code, build)
    fields = dict(code.fields)
    targets, statics = list(build.targets), list(build.statics)
    uses, creating = set(build.uses), list(build.creating)
    try:
        return token_before(code, build)
    except Unsupported as error:
        if not error.node_kind.startswith("effect:Token") or IN_DOUBT.search(
            str(error)
        ):
            raise
        code.fields.clear()
        code.fields.update(fields)
        build.targets[:], build.statics[:] = targets, statics
        build.creating[:] = creating
        build.uses.clear()
        build.uses.update(uses)
        try:
            return described(code, build)
        except Unsupported as own:
            raise error from own


EFFECTS.readers["Token"] = token

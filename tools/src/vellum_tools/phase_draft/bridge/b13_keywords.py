"""Bestow and evoke, and the keywords `vellum_card` has no builder for.

Bestow is a casting option whose card also has the face's bestowed form, which
`draft.compose` writes. Evoke is a casting option and the ability that sacrifices the
permanent. A keyword with no builder is refused by name, so that the coverage report
counts it.
"""

from __future__ import annotations

from ..build import Ability, Build, Drop
from ..keywords_params import MANA, SPELL, checked_cost, parts, printed
from ..node import Json, Node, Unsupported
from ..registry import KEYWORD_EXPANSIONS, KEYWORDS, KeywordReader

UNBUILT: tuple[str, ...] = (
    "Afterlife",
    "Assist",
    "Awaken",
    "Champion",
    "Cipher",
    "Escalate",
    "Freerunning",
    "Phasing",
    "Recover",
)


def mana_keyword(key: str, value: object, build: Build) -> str:
    """The mana of a `{"type": "Mana", "data": <Cost>}` payload, which the line prints."""
    node = Node(value, f"keyword:{key}")
    node.expect("type", "Mana", required=True)
    data = node.take("data")
    node.finish()
    match = printed(key, build, rf"{key} ({MANA})")
    return checked_cost(key, data, match[1])


def bestow(value: object, build: Build) -> str:
    cost = mana_keyword("Bestow", value, build)
    types = build.card_type
    core = types.get("core_types") if isinstance(types, dict) else None
    if not isinstance(core, list) or not {"Creature", "Enchantment"} <= set(core):
        raise Unsupported(
            "keyword Bestow: not an enchantment creature", "keyword:Bestow.card_type"
        )
    build.casting.append(f"CastingOption::Bestow({cost})")
    return ""


def evoke(value: object, build: Build) -> Ability:
    cost = mana_keyword("Evoke", value, build)
    build.casting.append(f"CastingOption::Evoke {{ cost: {cost}, parts: &[] }}")
    return Ability("Ability::evoke()")


def evoke_sacrifice(value: object) -> list[Drop]:
    """Phase's own copy of CR 702.74a's sacrifice trigger, which `Ability::evoke` is."""
    trigger: Json = {
        "mode": "ChangesZone",
        "execute": {
            **SPELL,
            "effect": {
                "type": "Sacrifice",
                "target": {"type": "SelfRef"},
                "count": {"type": "Fixed", "value": 1},
            },
        },
        "valid_card": {"type": "SelfRef"},
        "origin": None,
        "destination": "Battlefield",
        "trigger_zones": [],
        "phase": None,
        "optional": False,
        "damage_kind": "Any",
        "secondary": False,
        "valid_target": None,
        "valid_source": None,
        "description": (
            "CR 702.74a: When this permanent enters, if its evoke cost was paid, "
            "sacrifice it."
        ),
        "constraint": None,
        "condition": {"type": "CastVariantPaid", "variant": "Evoke"},
        "batched": False,
    }

    def drop(field: str, raw: Json) -> bool:
        return field == "triggers" and raw == trigger

    return [drop]


def card_of(face: str, name: str, build: Build) -> tuple[str, str]:
    """The card of one face: what goes above `pub static CARD` and its expression, both
    empty without a face. A bestow card also holds the face's bestowed form, so the face
    is named first."""
    if not face:
        return "", ""
    if not any(o.startswith("CastingOption::Bestow(") for o in build.casting):
        return "", f"{face}.card()"
    return (
        f"const FACE: Face = {face};\n",
        f"card(Card::{name}, &[FACE, FACE.bestowed()])",
    )


def unbuilt(name: str) -> KeywordReader:
    def read(value: object, build: Build) -> None:
        build.description = next(
            (p for p in parts(build) if p.casefold().startswith(name.casefold())), ""
        )
        raise Unsupported(f"keyword {name}: no builder", f"keyword:{name}")

    return read


KEYWORDS.register("Bestow", bestow)
KEYWORDS.register("Evoke", evoke)
KEYWORD_EXPANSIONS.register("Evoke", evoke_sacrifice)
for _name in UNBUILT:
    KEYWORDS.register(_name, unbuilt(_name))

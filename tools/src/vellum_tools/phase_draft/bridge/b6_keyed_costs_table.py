"""Phase's keyed casting costs: spectacle, surge, web-slinging, sneak and jump-start.

Phase lists these keywords in `keywords` as `{"Spectacle": <Cost>}`, `{"Surge": <Cost>}`,
`{"WebSlinging": <Cost>}` and `{"Sneak": <Cost>}`, and jump-start as the bare string
`"JumpStart"`. Each becomes a `CastingOption::keyed` on the face's `.casting(&[..])`, with
the cost's mana. A `Cost` with anything besides `generic` and `shards` is rejected as
`keyword:<Name>.cost`, since the keyword's own parts (web-slinging's and sneak's return,
jump-start's discard) are the table's, not the cost's.

"If its sneak cost was paid" is the condition `{"type": "CastVariantPaid", "variant":
"Sneak"}`, read as `Condition::Paid(CastingKind::Sneak)`, and likewise for the other three
kinds. Phase drops the surge and spectacle conditions of Crush of Tentacles and Rix Maadi
Reveler from its nodes, so those abilities stay rejected by their own readers.
"""

from __future__ import annotations

from ..build import Build
from ..keywords_params import MANA, checked_cost, printed
from ..node import Node, Unsupported
from ..registry import CONDITIONS, KEYWORDS, KeywordReader

# Phase's keyword name, Vellum's `CostKeyword` and the Oracle keyword.
KEYED: dict[str, tuple[str, str]] = {
    "Spectacle": ("Spectacle", "Spectacle"),
    "Surge": ("Surge", "Surge"),
    "WebSlinging": ("WebSlinging", "Web-slinging"),
    "Sneak": ("Sneak", "Sneak"),
}

# Phase's cast variant and the `CastingKind` a card asks was paid.
PAID: dict[str, str] = {
    "Spectacle": "Spectacle",
    "Surge": "Surge",
    "WebSlinging": "WebSlinging",
    "Sneak": "Sneak",
}


def keyed(name: str) -> KeywordReader:
    """The reader of the keyword `name`, whose payload is a mana `Cost`."""
    keyword: str = KEYED[name][0]
    oracle: str = KEYED[name][1]

    def read(value: object, build: Build) -> None:
        node = Node(value, f"keyword:{name}.cost")
        extra = set(node.fields) - {"type", "generic", "shards"}
        if extra:
            raise Unsupported(
                f"keyword {name}: a cost of more than mana", f"keyword:{name}.cost"
            )
        mana = checked_cost(
            name, value, printed(oracle, build, rf"{oracle} ({MANA})")[1]
        )
        build.casting.append(f"CastingOption::keyed(CostKeyword::{keyword}, {mana})")
        return None

    return read


def jump_start(value: object, build: Build) -> None:
    """Jump-start, a bare keyword: the face's own mana cost and a discard."""
    if value is not None:
        raise Unsupported(
            f"keyword JumpStart: unexpected {value!r}", "keyword:JumpStart"
        )
    build.description = "Jump-start"
    build.casting.append("CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)")
    return None


def cast_variant_paid(node: Node, build: Build) -> str:
    """ "If its sneak cost was paid": the spell was cast for that keyword's cost."""
    variant = node.take("variant")
    if not isinstance(variant, str) or variant not in PAID:
        raise Unsupported(
            f"condition CastVariantPaid: unsupported variant {variant!r}",
            f"condition:CastVariantPaid:{variant}",
        )
    return f"Condition::Paid(CastingKind::{PAID[variant]})"


for _name in KEYED:
    KEYWORDS.register(_name, keyed(_name))
KEYWORDS.register("JumpStart", jump_start)
CONDITIONS.register("CastVariantPaid", cast_variant_paid)

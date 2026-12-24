"""Readers for emblems, the monarch and winning the game.

An emblem's abilities are the triggers and static abilities that Phase lists under
`CreateEmblem`, each read by the reader a permanent's would be. Phase also writes "You
have no maximum hand size for the rest of the game." as a `CreateEmblem`, so the Oracle
text must say "You get an emblem with".
"""

from __future__ import annotations

import json
import re
from .. import statics, triggers
from ..build import Ability, Build
from ..effects import affected, targeted
from ..node import Json, Node, Unsupported, items
from ..registry import EFFECTS

QUOTED: re.Pattern[str] = re.compile(r"""\b[Yy]ou get an emblem with (["'])(.+)\1""")
SELF_NAMED: re.Pattern[str] = re.compile(
    r"\bthis (?:artifact|creature|enchantment|land|permanent)\b", re.I
)
MONARCH = "&crate::designations::THE_MONARCH"


def reject(kind: str, why: str) -> Unsupported:
    return Unsupported(f"{kind}: {why}", kind)


def plain(build: Build, kind: str) -> None:
    scope = build.scope
    if scope.all_players or scope.duration is not None or scope.up_to:
        raise reject(f"effect:{kind}@scope", "not one player, once")


def win_game(code: Node, build: Build) -> str:
    """ "You win the game" (CR 104.2b)."""
    plain(build, "WinTheGame")
    code.expect("target", {"type": "Controller"}, required=True)
    if not re.search(r"\byou win the game\b", build.description, re.I):
        raise reject("effect:WinTheGame@wording", "the text differs")
    return "win_game(you())"


def become_monarch(code: Node, build: Build) -> str:
    """ "You become the monarch" and "Target player becomes the monarch" (CR 725)."""
    plain(build, "BecomeMonarch")
    named = code.fields.setdefault("target", {"type": "Controller"})
    if named not in ({"type": "Controller"}, {"type": "Player"}):
        raise reject("effect:BecomeMonarch.target", "no such player")
    getter = (
        r"\byou become"
        if named == {"type": "Controller"}
        else r"\btarget player becomes"
    )
    if not re.search(rf"{getter} the monarch\b", build.description, re.I):
        raise reject("effect:BecomeMonarch@wording", "the text differs")
    subject = affected(code, build, "BecomeMonarch")
    if MONARCH not in build.creating:
        build.creating.append(MONARCH)
    return targeted(build, subject, f"become_monarch({subject.players})")


def command_zone(value: object, field: str) -> Json:
    """An emblem's trigger or static ability as a permanent's, which Phase marks as one
    that works in the command zone (CR 114.4)."""
    node = Node(value, f"CreateEmblem.{field}")
    zones = "trigger_zones" if field == "triggers" else "active_zones"
    node.expect(zones, ["Command"], required=True)
    plainly = ["Battlefield"] if field == "triggers" else []
    return {**node.fields, zones: plainly}


def emblem_build(build: Build, text: str) -> Build:
    """The build of the emblem's own face, which shares what the card's file holds."""
    return Build(
        oracle_lines=[text],
        card_name=build.card_name,
        made_tokens=build.made_tokens,
        crate_token_faces=build.crate_token_faces,
        statics=list(build.statics),
        creating=list(build.creating),
        description=text,
    )


def quoting(text: str) -> str:
    """The words of an ability without its case, its period, which quote marks it uses or
    how it names its source."""
    return SELF_NAMED.sub("~", text.strip(".").replace("'", '"')).casefold()


def emblem_abilities(code: Node, own: Build, text: str) -> list[Ability]:
    found: list[Ability] = []
    for field, read in (
        ("triggers", lambda raw: triggers.abilities(raw, own)),
        ("statics", lambda raw: [statics.static(raw, own)]),
    ):
        for value in items(code.take(field, [])):
            raw = command_zone(value, field)
            # The readers take the quoted words as the text of the ability.
            said = str(raw.get("description") or "")
            if said and quoting(said) not in quoting(text):
                raise reject("effect:CreateEmblem@wording", "an ability not quoted")
            own.new_ability()
            own.description = text
            raw.pop("description", None)
            found.extend(read({**raw, "description": text}))
    return found


def create_emblem(code: Node, build: Build) -> str:
    """ "You get an emblem with "..."" (CR 114.1)."""
    plain(build, "CreateEmblem")
    quoted = QUOTED.search(build.description)
    if quoted is None:
        raise reject("effect:CreateEmblem@wording", "no quoted ability of yours")
    text = quoted[2].replace("'{", '"{').replace(".'", '."')
    own = emblem_build(build, text)
    abilities = emblem_abilities(code, own, text)
    if not abilities:
        raise reject("effect:CreateEmblem", "an emblem with no ability")
    # A quoted "target" that no ability takes is one Phase dropped.
    if re.search(r"\btarget\b", text) and not (
        own.grants or any(ability.targets for ability in abilities)
    ):
        raise reject("effect:CreateEmblem@target", "a dropped target")
    if (
        own.following
        or own.delayed
        or own.casting
        or own.additional
        or own.flags
        or own.excepts
        or any(ability.relative_index is not None for ability in abilities)
    ):
        raise reject("effect:CreateEmblem@parts", "an ability that needs more")
    taken = sum(line.startswith("pub static EMBLEM") for line in build.statics)
    name = f"EMBLEM_{taken + 1}" if taken else "EMBLEM"
    listed = "".join(f"    {ability.expression()},\n" for ability in abilities)
    face = f"Face::EMPTY.abilities(&[\n{listed}])"
    if own.grants:
        face += f".grants(&[{', '.join(own.grants)}])"
    title = json.dumps(f"{build.card_name} Emblem", ensure_ascii=False)
    made = own.creating[len(build.creating) :]
    definition = f"card({title}, &[{face}])"
    if made:
        definition += f".creating(&[{', '.join(made)}])"
    build.uses |= own.uses
    build.statics.extend(own.statics[len(build.statics) :])
    build.statics.append(f"pub static {name}: CardDef = {definition};")
    build.creating.append(f"&{name}")
    return f"get_emblem(you(), &{name})"


EFFECTS.register("WinTheGame", win_game)
EFFECTS.register("BecomeMonarch", become_monarch)
EFFECTS.register("CreateEmblem", create_emblem)

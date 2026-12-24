"""Instructions repeated a number of times, and optional ones another player may take.

- `repeat_for` of a fixed number repeats an instruction that targets nothing: "proliferate
  twice". A counted "for each ..., create a token" is one creation of that many tokens.
- `optional_player` names who may take an optional instruction. The instruction itself has
  to name that player too, since `may(..)` does not change who carries it out.
- "Its controller may search their library for a land card, put it onto the battlefield,
  then shuffle" is several Phase nodes, read here as one `may(.., &search(..))`.
"""

from __future__ import annotations

import re
from typing import cast

from ..amounts import amount
from ..build import Build, Link
from ..library_search import link_effect, searched_filter
from ..node import Json, Node, Unsupported, fixed, tag
from ..registry import ABILITY_FIELDS, EFFECT_CHOICES, EFFECTS, Reader, Wrapper

# The effects that are done again, one time after another, for a fixed number.
REPEATED = ("Proliferate", "Investigate", "Incubate", "ManifestDread", "Populate")
# Who `optional_player` names, the Vellum `Players` of the ability's one target and the
# role the words give them ("its controller may", "that land's controller may").
OTHERS: dict[str, tuple[str, str]] = {
    "ParentTargetController": ("controller_of", "controller"),
    "ParentTargetOwner": ("owner_of", "owner"),
}
ONCE: dict[str, object] = {"type": "Fixed", "value": 1}


def unchanged(expression: str) -> str:
    return expression


def repeat_for(value: object, build: Build, link: Link) -> Wrapper:
    build.repeat_for = value
    # A wrapper that changes nothing still keeps a fold from dropping the repetition.
    return unchanged


def repeat_timing(value: object, build: Build, link: Link) -> None:
    """Tokens made "for each" are all made at once, which one creation of that many says."""
    if value != "SimultaneousInstances" or build.repeat_for is None:
        raise Unsupported(
            "ability.repeat_timing: unsupported value", "ability.repeat_timing"
        )


def other_player(value: object, build: Build) -> tuple[str, str]:
    """The `Players` expression of `optional_player`, and a pattern of the words that name
    them."""
    kind = tag(value)
    if value != {"type": kind} or kind not in OTHERS or len(build.targets) != 1:
        raise Unsupported(
            f"ability.optional_player: unsupported {kind}",
            f"ability.optional_player@{kind}",
        )
    function, role = OTHERS[str(kind)]
    return f"{function}(target())", rf"\b(?:its|that \w+'s) {role} may\b"


def optional_player(value: object, build: Build, link: Link) -> Wrapper:
    named = other_player(value, build)
    player: str = named[0]
    words = named[1]
    if not re.search(words, build.description, re.IGNORECASE):
        raise Unsupported(
            "ability.optional_player: the text does not say who may",
            "ability.optional_player@wording",
        )
    build.may_by_other = True

    def wrap(expression: str) -> str:
        if player not in expression:
            raise Unsupported(
                "ability.optional_player: the instruction does not name the player",
                "ability.optional_player@doer",
            )
        return f"may({player}, &{expression})"

    return wrap


def read_once(kind: str, code: Node, build: Build) -> str:
    """The instruction done once. The `Investigate` reader refuses a sentence with a count,
    which `repeat_for` is, so it does not see the sentence."""
    if kind != "Investigate":
        return EFFECTS.reader(kind)(code, build)
    text, build.description = build.description, ""
    try:
        return EFFECTS.reader(kind)(code, build)
    finally:
        build.description = text


def incubate(code: Node, build: Build) -> str:
    """ "Incubate N" (CR 701.53a), with the predefined Incubator token."""
    if build.scope.duration is not None or build.scope.all_players:
        raise Unsupported("Incubate: a duration or player scope", "effect:Incubate")
    count = amount(code.take("count"), build)
    build.uses.add("use crate::tokens::{INCUBATOR, incubate};")
    if "&INCUBATOR" not in build.creating:
        build.creating.append("&INCUBATOR")
    return f"Effect::Keyword(&incubate({count}))"


def repeated(kind: str, value: object) -> Reader:
    def read(code: Node, build: Build) -> str:
        unsupported = Unsupported(
            f"ability.repeat_for: unsupported on {kind}", f"ability.repeat_for@{kind}"
        )
        if tag(value) == "Ref" and kind == "Token":
            if code.fields.get("count") != ONCE:
                raise unsupported
            code.fields["count"] = value
            return EFFECTS.reader(kind)(code, build)
        if tag(value) != "Fixed" or kind not in REPEATED:
            raise unsupported
        times = fixed(value, 2, 10)
        before = len(build.targets)
        once = read_once(kind, code, build)
        if len(build.targets) != before:
            raise unsupported
        return f"sequence(&[{', '.join([once] * times)}])"

    return read


def plain(link: object) -> Json:
    """A later link of a search, which has no condition or choice of its own."""
    node = cast(Json, link) if isinstance(link, dict) else {}
    if node.get("condition") is not None or node.get("optional"):
        raise Unsupported("SearchLibrary: a gated link", "SearchLibrary.sub_ability")
    return node


def search_by_controller(code: Node, build: Build) -> str:
    """The search of the target's controller, and the move and shuffle after it, which are
    taken off the links that `compose` still has to read."""
    player, _ = other_player(code.take("target_player"), build)
    card = searched_filter(code.take("filter"), build)
    code.expect("count", {"type": "Fixed", "value": 1}, required=True)
    reveal = code.take("reveal", False)
    move_link = plain(build.chain_after)
    move = link_effect(Node(move_link, "ability"), "ChangeZone")
    move.expect("origin", "Library", required=True)
    destination = move.take("destination")
    move.expect("target", {"type": "Any"}, required=True)
    tapped = move.take("enter_tapped", False)
    for key in (
        "owner_library",
        "enter_transformed",
        "under_your_control",
        "enters_attacking",
    ):
        move.expect(key, False)
    move.finish()
    after = plain(move_link.get("sub_ability"))
    text = build.description.lower()
    if destination == "Hand" and reveal is True:
        # Phase says the move to the hand a second time, of the card found.
        second = link_effect(Node(after, "ability"), "ChangeZone")
        second.expect("destination", "Hand", required=True)
        second.expect("target", {"type": "ParentTarget"}, required=True)
        for key in (
            "origin",
            "owner_library",
            "enter_transformed",
            "under_your_control",
            "enter_tapped",
            "enters_attacking",
        ):
            second.take(key)
        second.finish()
        after = plain(after.get("sub_ability"))
        found = "RevealToHand" if "reveal it, put it into their hand" in text else ""
    elif destination == "Battlefield" and reveal is False:
        it = "put it onto the battlefield" in text
        that = "put that card onto the battlefield" in text
        tapped_said = "onto the battlefield tapped" in text
        found = ""
        if (it or that) and tapped is tapped_said:
            found = "OntoBattlefield" if it else "ThatCardOntoBattlefield"
            if tapped_said:
                found = "OntoBattlefieldTapped"
    else:
        found = ""
    if not found or "then shuffle" not in text:
        raise Unsupported("SearchLibrary: unsupported wording", "SearchLibrary.wording")
    shuffle = link_effect(Node(after, "ability"), "Shuffle")
    shuffle.expect("target", {"type": "ParentTargetController"}, required=True)
    shuffle.finish()
    # What follows the shuffle is a sentence of its own, which `compose` reads.
    build.chain_after = after.get("sub_ability")
    # The "may" covers the search alone, which is all read here.
    build.searched = True
    return f"search({player}, {card}, Found::{found})"


def choice(kind: str, code: Node, build: Build) -> Reader | None:
    value, build.repeat_for = build.repeat_for, None
    if value is not None:
        return repeated(kind, value)
    if kind == "SearchLibrary" and tag(code.fields.get("target_player")) == (
        "ParentTargetController"
    ):
        return search_by_controller
    return None


EFFECTS.register("Incubate", incubate)
ABILITY_FIELDS.register("repeat_for", repeat_for)
ABILITY_FIELDS.register("repeat_timing", repeat_timing)
ABILITY_FIELDS.register("optional_player", optional_player)
EFFECT_CHOICES.add(choice)

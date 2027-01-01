"""XMage's card classes: the class XMage names a card's, and where its source is in the
oracle checkout. The exporter (xmage.py) names its test classes after them, and `card brief`
prints a card's as a reference.
"""

from __future__ import annotations

import functools
import re
import unicodedata
from pathlib import Path

from . import paths


def card_class(card: str) -> str:
    """The class XMage names a card's: its name's letters and digits, each word capitalized,
    accents dropped: `JaceTheMindSculptor`, `FireIce`."""
    folded = unicodedata.normalize("NFKD", card.replace("Æ", "Ae").replace("æ", "ae"))
    words = re.sub(r"[^A-Za-z0-9 ]", "", folded).split()
    return "".join(w[0].upper() + w[1:] for w in words)


def checkout() -> Path:
    """XMage's checkout, where `just oracle-setup` clones it: oracles.checkout(oracles.XMAGE),
    which card brief cannot import (oracles imports forge.py: K16)."""
    return paths.cache_root() / "oracles" / "xmage"


def java_escaped(name: str) -> str:
    """`name` as a Java string literal writes it, whose quotation marks have a backslash."""
    return name.replace('"', '\\"')


# One card of a set file: its name as the Java string literal writes it, and its class.
LISTED: re.Pattern[str] = re.compile(
    r'new SetCardInfo\("((?:[^"\\]|\\.)*)"[^;]*?mage\.cards\.(\w)\.(\w+)\.class'
)


@functools.lru_cache(maxsize=1)
def listed_classes(root: Path) -> dict[str, list[tuple[str, str]]]:
    """The folder and class that each set file in the XMage checkout at `root` lists first for
    a card, by the card's name as Java writes it, in the order of the files' names. The files
    are read once per process, because an export asks for many names that have no class of
    their own, such as a token's, and there are hundreds of set files."""
    classes: dict[str, list[tuple[str, str]]] = {}
    for sets in sorted((root / "Mage.Sets" / "src" / "mage" / "sets").glob("*.java")):
        first: dict[str, tuple[str, str]] = {}
        for match in LISTED.finditer(sets.read_text(errors="replace")):
            first.setdefault(match.group(1), (match.group(2), match.group(3)))
        for name, found in first.items():
            classes.setdefault(name, []).append(found)
    return classes


def card_source(card: str, root: Path) -> Path | None:
    """The source of a card's class in the XMage checkout at `root`: by its name, else by its
    first face's, else as a set file lists it (`new SetCardInfo("Name", ..., mage.cards.x.Class
    .class)`); None if XMage has no such card."""
    cards = root / "Mage.Sets" / "src" / "mage" / "cards"
    for name in dict.fromkeys((card, card.split(" // ")[0])):
        found = card_class(name)
        if found and (path := cards / found[0].lower() / f"{found}.java").is_file():
            return path
    for letter, found in listed_classes(root).get(
        java_escaped(card.split(" // ")[0]), ()
    ):
        if (path := cards / letter / f"{found}.java").is_file():
            return path
    return None


def uses(card: str, name: str) -> bool:
    """Whether XMage's class for `card` mentions `name`, such as an effect class it uses."""
    path = card_source(card, checkout())
    return path is not None and name in path.read_text(errors="replace")


def moves_matches_unasked(source: str) -> bool:
    """Whether XMage's class for `source` puts every matching card into its owner's hand itself
    (`RevealLibraryPutIntoHandEffect`, Merfolk Wayfinder's) and has no effect that picks.
    """
    return uses(source, "RevealLibraryPutIntoHandEffect") and not any(
        uses(source, name)
        for name in (
            "LookLibraryAndPickControllerEffect",
            "RevealLibraryPickControllerEffect",
        )
    )


def reveal_pick_optional(card: str) -> bool:
    """Whether XMage's class for `card` calls `RevealLibraryPickControllerEffect` with
    `optional = true` (the 5-arg default, or an explicit `true` 6th argument), so XMage
    asks `chooseUse` before `chooseTarget`."""
    path = card_source(card, checkout())
    if path is None:
        return False
    text = path.read_text(errors="replace")
    return any(
        not re.search(r",\s*false\s*$", call.group(1))
        for call in re.finditer(
            r"new\s+RevealLibraryPickControllerEffect\(([^;]*?)\)", text
        )
    )


def call_arguments(text: str, start: int) -> list[str]:
    """The arguments of the call whose opening parenthesis is just before `start`."""
    arguments = [""]
    depth = 0
    for ch in text[start:]:
        if ch == ")" and depth == 0:
            break
        depth += (ch == "(") - (ch == ")")
        if ch == "," and depth == 0:
            arguments.append("")
        else:
            arguments[-1] += ch
    return [argument.strip() for argument in arguments]


def look_pick_optional(card: str) -> bool:
    """Whether XMage's class for `card` picks among the cards it looks at with a
    `LookLibraryAndPickControllerEffect`, or a subclass of its own, that asks whether to pick
    (`chooseUse`) before it asks which (`chooseTarget`). It does where the effect has a filter
    and no last argument `false`."""
    path = card_source(card, checkout())
    if path is None:
        return False
    text = path.read_text(errors="replace")
    effect = "LookLibraryAndPickControllerEffect"
    calls = rf"new\s+{effect}\("
    if f"extends {effect}" in text:
        calls += r"|super\((?=\s*[^,;()]+,[^;]*PutCards\.)"
    return any(
        len(arguments := call_arguments(text, call.end())) >= 5
        and not arguments[2].startswith("PutCards.")
        and arguments[-1] != "false"
        for call in re.finditer(calls, text)
    )


def optional_trigger(card: str) -> bool:
    """Whether XMage's class for `card` declares an optional triggered ability."""
    path = card_source(card, checkout())
    return path is not None and bool(
        re.search(
            r"TriggeredAbility\([^;]*,\s*true\s*\)", path.read_text(errors="replace")
        )
    )


def search_put_in_play_skips_may(card: str) -> bool:
    """Whether XMage's class for `card` uses `SearchLibraryPutInPlayEffect` without its
    optional flag (and without an optional trigger or `chooseUse`), so XMage searches
    directly without asking yes or no. "Do this only once each turn" makes a trigger optional
    too (`TriggeredAbilityImpl.setDoOnlyOnceEachTurn`), as Deep Gnome Terramancer's is.
    """
    path = card_source(card, checkout())
    if path is None:
        return False
    text = path.read_text(errors="replace")
    asks_first = "chooseUse(" in text or "setDoOnlyOnceEachTurn(true)" in text
    if asks_first or optional_trigger(card):
        return False
    match = re.search(r"new\s+SearchLibraryPutInPlayEffect\(", text)
    if match is None:
        return False
    args = call_arguments(text, match.end())
    return len(args) < 4 or args[-1] != "true"


def pays_one_or_more(card: str) -> bool:
    """Whether XMage's class for `card` asks whether to pay any energy (`chooseUse`) and then for
    a number from 1 (`getAmount`), as Localized Destruction's does."""
    if not (uses(card, "getAmount(1, ") and uses(card, "new PayEnergyCost(")):
        return False
    if uses(card, "chooseUse("):
        return True
    path = card_source(card, checkout())
    return path is not None and bool(
        re.search(
            r"TriggeredAbility\([^;]*,\s*true\)", path.read_text(errors="replace")
        )
    )


def yes_no_colors(card: str) -> tuple[str, str] | None:
    """The two colors that XMage's class for `card` offers as the yes and the no of one
    question (`chooseUse(..., "Red", "Green", source, game)`), as Domri, Anarch of Bolas
    does for "Add {R} or {G}"."""
    path = card_source(card, checkout())
    if path is None:
        return None
    color = r'"(White|Blue|Black|Red|Green)"'
    asked = re.search(
        rf"\bchooseUse\([^;{{]*?{color},\s*{color},\s*source,\s*game",
        path.read_text(errors="replace"),
    )
    return (asked[1], asked[2]) if asked else None


def yes_no_tokens(card: str) -> tuple[str, str] | None:
    """The token subtypes XMage offers as the yes and no of a single question."""
    path = card_source(card, checkout())
    if path is None:
        return None
    asked = re.search(
        r'\bchooseUse\(\s*\w+, "Create a \w+ token or a \w+ token\?",'
        r'\s*null,\s*"([\w ]+)",\s*"([\w ]+)",\s*source,\s*game',
        path.read_text(errors="replace"),
    )
    return (asked[1], asked[2]) if asked else None


def mana_amount_with_remainder(card: str) -> str | None:
    """The color XMage asks an amount for when all remaining mana goes to the other color."""
    path = card_source(card, checkout())
    if path is None:
        return None
    asked = re.search(
        r'\bgetAmount\([^;]*?"How much <b>([A-Z]+)</b> mana[^;]*?another mana goes to',
        path.read_text(errors="replace"),
    )
    return asked[1].title() if asked else None


def takes_up_to_one(card: str) -> bool:
    """Whether XMage's class for `card` picks up to one card without a yes or no first."""
    return uses(card, "new TargetCard(0, 1") and not uses(card, "chooseUse")


def exiles_spell_as_cost(card: str) -> bool:
    """Whether XMage's class for `card` has a cost of its own that exiles a spell its player
    controls, as Synthesis Pod's does. It asks which one with `chooseTarget`, though the spell
    is no target."""
    return bool(card) and uses(
        card, "player.chooseTarget(Outcome.Exile, this.getTargets().get(0),"
    )


def blight_as_target(card: str) -> bool:
    """Whether the card's own counter cost takes the creature from the target queue."""
    return uses(card, ".chooseTarget(Outcome.UnboostCreature,")


def votes_for_one(card: str) -> bool:
    """Whether XMage's class for `card` has each player vote for a player or an object
    (`VoteHandler`), and not for "up to one", whose first vote may be declined too."""
    return uses(card, "extends VoteHandler<") and not uses(
        card, "new TargetCreaturePermanent(0, 1)"
    )


def voter_chooses_as_target(card: str) -> bool:
    """Whether XMage's class for `card` has each voter choose a creature they control with
    `chooseTarget`, though nothing is targeted, as Elrond of the White Council's does.
    """
    return uses(card, "TwoChoiceVote") and uses(
        card, "player.chooseTarget(Outcome.Detriment, target, source, game)"
    )


def returns_as_target(card: str) -> bool:
    """Whether XMage's class for `card` has each player choose a card of their own graveyard
    with `chooseTarget`, which the test player answers from its target queue, as Exhume's.
    """
    return uses(card, "new TargetCardInYourGraveyard(") and (
        uses(card, "player.chooseTarget(") or uses(card, "controller.chooseTarget(")
    )


def returns_several_as_targets(card: str) -> bool:
    """Whether XMage's class for `card` has its controller choose any of a counted number of
    graveyard cards with `chooseTarget`, though the card targets none of them, as Cass, Hand of
    Vengeance's does. The test player's choice ends by itself once it has taken them all, which it
    does not where the class gives no count, as Storm Herald's."""
    path = card_source(card, checkout())
    if path is None:
        return False
    text = path.read_text(errors="replace")
    return "controller.chooseTarget(" in text and bool(
        re.search(r"new TargetCard\(\s*0,(?!\s*Integer)[^;]*?Zone\.GRAVEYARD", text)
    )


def sacrifices_up_to_one(card: str) -> bool:
    """Whether XMage's class for `card` says "you may sacrifice a permanent" with a choice of up
    to one permanent and no yes or no before it, as Tiger-Tribe Hunter's does."""
    return (
        (
            uses(card, "0, 1, StaticFilters.FILTER_CONTROLLED")
            or uses(card, "new TargetSacrifice(0, 1,")
        )
        and uses(card, ".sacrifice(source, game)")
        and not uses(card, "chooseUse")
        and not uses(card, "new DoIfCostPaid(")
    )


def pays_two_exiles(card: str) -> bool:
    """Whether XMage's class for `card` offers to exile two permanents as one cost, as
    Fugitive of the Judoon's does."""
    return (
        uses(card, "new DoIfCostPaid(")
        and uses(card, "new CompositeCost(")
        and (uses(card, "new ExileTargetCost("))
    )


def asks_to_put_looked_at(card: str) -> bool:
    """Whether XMage's class for `card` asks "Put <card> onto the battlefield?" about the card it
    looked at, where Vellum offers a pick of that card, as Kenessos, Priest of Thassa's does.
    """
    return uses(
        card, '.chooseUse(outcome, "Put " + card.getName() + " onto the battlefield?"'
    )


def asks_to_bottom(card: str) -> bool:
    """Whether XMage's class for `card` asks "Put <card> on bottom of library?", a yes for
    the bottom, where Vellum's top-or-bottom prompt takes a yes for the top, as Write into
    Being's does."""
    return uses(card, ' on bottom of library?"')


def targets_chosen_player(card: str) -> bool:
    """Whether XMage's class for `card` has its controller choose a player with `chooseTarget`
    as it resolves, as Loxodon Peacekeeper's does among the players tied for the lowest life
    total. The test player takes such an answer from its targets and not from its choices.
    """
    if uses(card, "controller.chooseTarget(Outcome.Detriment, targetOpponent"):
        return True
    return uses(card, "controller.chooseTarget(outcome, target,") and (
        uses(card, "new TargetOpponent(true)")
        or uses(card, "TargetPlayer target = new TargetPlayer(1, 1, true")
        or uses(card, "TargetPlayer target = new TargetPlayer(2, 2, true")
    )


def xmage_cards(checkout: Path) -> set[str]:
    """The card names XMage implements: every set file lists its cards as
    `new SetCardInfo("Name", ...`. A set lists a card XMage has not implemented
    on a commented-out line (`//cards.add(new SetCardInfo("Mind Bend", ...`),
    or removes it via an `unfinished` list, neither of which counts."""
    names: set[str] = set()
    pattern = re.compile(r'^\s*cards\.add\(new SetCardInfo\("((?:[^"\\]|\\.)*)"', re.M)
    unfinished_block = re.compile(r"\bunfinished\s*=\s*Arrays\.asList\(([^)]*)\)", re.S)
    quoted = re.compile(r'"((?:[^"\\]|\\.)*)"')
    for path in (checkout / "Mage.Sets" / "src" / "mage" / "sets").glob("*.java"):
        text = path.read_text(errors="replace")
        excluded: set[str] = set()
        if "unfinished.contains" in text:
            for block in unfinished_block.finditer(text):
                excluded.update(m.group(1) for m in quoted.finditer(block.group(1)))
        for m in pattern.finditer(text):
            name = m.group(1)
            if name not in excluded:
                # Java escapes the quotation marks of Henzie "Toolbox" Torre.
                names.add(name.replace('\\"', '"'))
    return names


def chooses_aura_for_each(source: str) -> bool:
    """Whether resolving `source` picks an Aura card for one permanent after another with
    `chooseTarget`, as Liberated Livestock's effect does for its tokens."""
    return uses(source, "controller.chooseTarget(") and uses(
        source, "AuraCardCanAttachToPermanentId"
    )


def attaches_any_number_unasked(source: str) -> bool:
    """Whether XMage's class for `source` picks any number of permanents to attach and never
    asks whether to, as Heavenly Blademaster's "you may attach any number" does."""
    return (
        uses(source, "new TargetPermanent(0, Integer.MAX_VALUE")
        and uses(source, "addAttachment(")
        and not uses(source, "chooseUse(")
    )

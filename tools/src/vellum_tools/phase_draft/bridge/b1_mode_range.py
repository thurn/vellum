"""Phase's `modal` with a range of choices: "Choose one or both —" and "Choose one or more —".

Phase writes a modal spell as one `Spell` ability per mode, with no description, and a
card-level `modal` object: `min_choices`, `max_choices`, `mode_count`, `mode_descriptions` and
`allow_repeat_modes`. `draft.phase_candidates` hands this reader the `modal` object with the
mode abilities added as `modes`, and skips them in the face's own ability list.

This reader drafts the whole spell ability as `Ability::modal(&Modal { .. })` with
`ModeCount::range(1, n)`, only where the Oracle text says the range in one of the two
wordings `Malformed::ModeRange` admits:

- "Choose one or both —" over two modes: `min_choices` 1, `max_choices` 2, `mode_count` 2.
- "Choose one or more —" over n modes, n at most four (`ModePicks::MAX_PICKS`):
  `min_choices` 1 and `max_choices` and `mode_count` n.

Phase folds a conditional extra pick into a range too: Molten Collapse's "Choose one. If you
descended this turn, you may choose both instead." reads as one to two. Its Oracle text says
"instead", which this reader rejects as `modal:conditional-extra`, because Vellum writes that
as `Modal.extra`. A range over more than four modes (Casualties of War) is
`modal:max_choices>4`, any other range `modal:range`, and an exact count (`min_choices ==
max_choices`) is read by `card.exact` instead.
"""

from __future__ import annotations

import re

from ..build import Ability, Build
from ..card import modes as mode_expressions
from ..node import Node, Unsupported, items
from ..registry import CARD_FIELDS

# Each wording, the fewest picks and the number of modes it allows.
ONE_OR_BOTH = "Choose one or both —"
ONE_OR_MORE = "Choose one or more —"
# The most modes a casting holds (`ModePicks::MAX_PICKS`).
MAX_PICKS = 4
# "you may choose both instead", "choose two instead": a conditional extra pick.
INSTEAD: re.Pattern[str] = re.compile(r"\bchoose\b[^.]*\binstead\b", re.IGNORECASE)


def mode_range(value: object, build: Build) -> list[tuple[str, Ability]]:
    node = Node(value, "modal")
    least = node.take("min_choices")
    most = node.take("max_choices")
    count = node.take("mode_count")
    descriptions = node.take("mode_descriptions")
    repeat = node.take("allow_repeat_modes")
    modes = node.take("modes")
    node.finish()
    lines = build.oracle_lines
    if any(INSTEAD.search(line) for line in lines):
        raise Unsupported(
            "modal: a conditional extra pick is `Modal.extra`",
            "modal:conditional-extra",
        )
    if not isinstance(most, int) or not isinstance(count, int):
        raise Unsupported(
            f"modal: unsupported range {least!r} to {most!r}", "modal:range"
        )
    if most > MAX_PICKS:
        raise Unsupported(
            f"modal: {most} modes is more than a casting holds", "modal:max_choices>4"
        )
    if least != 1 or most != count or repeat is not False:
        raise Unsupported(
            f"modal: unsupported range {least!r} to {most!r}", "modal:range"
        )
    wording = ONE_OR_BOTH if count == 2 else ONE_OR_MORE
    if wording not in lines:
        raise Unsupported(f"modal: Oracle text does not say {wording!r}", "modal:range")
    texts = [str(text) for text in items(descriptions)]
    raws = items(modes) if isinstance(modes, list) else []
    if len(texts) != count:
        raise Unsupported("modal: a mode has no description", "modal.modes")
    drafted = mode_expressions(texts, raws, build)
    modal = (
        "Ability::modal(&Modal { tiered: false, "
        f"choose: ModeCount::range(1, {count}), repeat: false, extra: None, "
        f"modes: &[{', '.join(drafted)}], spree: false }})"
    )
    text = "\n".join([wording, *(f"• {text}" for text in texts)])
    return [(text, Ability(modal))]


CARD_FIELDS.register("modal", mode_range)

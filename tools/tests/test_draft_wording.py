from vellum_tools.draft_wording import join_marks, same_but_for_joins


def joins(*names: str) -> str:
    listed = ", ".join(f"vellum_card::Join::{name}" for name in names)
    return f".joined(&[{listed}])"


def test_then_and_and_are_read_from_the_line() -> None:
    gift = (
        "Put a +1/+1 counter on target creature, then put a +1/+1 counter on each "
        "creature you control with a +1/+1 counter on it."
    )
    assert join_marks([gift]) == joins("Then")
    drain = "Target player mills two cards, draws two cards, and loses 2 life."
    assert join_marks([drain]) == joins("And", "And")


def test_you_is_marked_only_when_no_instruction_leaves_it_out() -> None:
    cutpurse = (
        "Whenever Dimir Cutpurse deals combat damage to a player, that player "
        "discards a card and you draw a card."
    )
    assert join_marks([cutpurse]) == ".says_you()" + joins("And")
    assert join_marks(["Draw a card. You draw a card."]) == ""


def test_a_timing_restriction_is_no_instruction() -> None:
    assert join_marks(["{T}: Draw a card. Activate only as a sorcery."]) == ""


def test_a_file_without_the_marks_is_the_same_draft() -> None:
    marked = (
        "Ability::spell()\n    .effect(&A)\n    .joined(&[\n        "
        "vellum_card::Join::Then,\n    ])\n    .says_you()"
    )
    assert same_but_for_joins("Ability::spell().effect(&A)", marked)
    assert not same_but_for_joins("Ability::spell().effect(&B)", marked)


def test_a_keyword_grant_is_no_instruction_of_its_own() -> None:
    line = "Target creature gets +1/+3 and gains flying until end of turn. Untap it."
    assert join_marks([line]) == ""


def test_a_full_stop_is_recorded_where_the_renderer_would_run_on() -> None:
    drain = "Each opponent loses 1 life. You gain life equal to the life lost this way."
    assert join_marks([drain]) == joins("Stop")

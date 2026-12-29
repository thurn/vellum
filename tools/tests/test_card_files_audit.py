"""Whole-repository audits over `engine/cards`.

These tests intentionally scan every card file and set crate under `engine/cards`, so they live
here instead of beside unit tests that can run on fixtures or single sample files.
"""

from vellum_tools import (
    card_crates,
    card_files,
    card_store,
    paths,
    scale_workspace,
    set_groups,
)


def test_every_card_file_is_where_its_first_printing_puts_it() -> None:
    files = card_files.files()
    assert len(files) >= 47
    groups = set_groups.SetGroups()
    with card_store.Store() as store:
        for path in files:
            name = card_files.name_of(path, store)
            assert name is not None, f"{path} is no card of its set in the store"
            record = store.card(name)
            assert record is not None and groups.card_path(record) == path
    rels = [p.relative_to(paths.REPO).as_posix() for p in files]
    assert len(card_files.cards_in(rels)) == len(files)


def test_names_has_a_constant_for_every_deck_card_and_card_file() -> None:
    constants = card_files.constants()
    assert constants["JACE_VRYNS_PRODIGY"] == "Jace, Vryn's Prodigy"
    assert constants["FOREST"] == "Forest"
    assert set(card_files.implemented()) <= set(constants.values())


def test_the_tree_holds_every_crate_current() -> None:
    """The `card-crates` check on the real tree."""
    assert card_crates.changes() == {}
    assert card_crates.extra() == []
    wanted = card_crates.wanted()
    assert wanted == [g.crate for g in set_groups.load() if g.crate in wanted]


def test_every_card_file_is_in_the_pool() -> None:
    pool, left = scale_workspace.sources()
    assert len(pool) > 40 and not left
    assert any(s.name == "Counterspell" for s in pool)

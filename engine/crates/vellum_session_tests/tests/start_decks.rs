//! The decks a start request names for each seat: a deck of `DECKS`, the mirror when the
//! opponent's deck is not named, or a random constructed deck picked from the game's seed.

use vellum_card_names::decks;
use vellum_protocol::{DECKS, RANDOM_DECK};
use vellum_session::{Format, start_match};

/// Each seat's decklist as `StartGame` holds it, for the deck `key`.
fn list(key: &str) -> Vec<(u8, String)> {
    (decks::named(key).unwrap().list.iter())
        .map(|&(count, name)| (count, name.to_owned()))
        .collect()
}

/// The key of the constructed deck whose list is `list`.
fn key_of(list: &[(u8, String)]) -> &'static str {
    (DECKS.iter())
        .find(|choice| !choice.shared && choice.format.is_none() && self::list(choice.key) == list)
        .map(|choice| choice.key)
        .expect("a constructed deck of DECKS")
}

#[test]
fn each_seat_plays_the_deck_its_request_names() {
    let start = start_match("legacy-jeskai-control", Some("dimir-hogaak"), "greedy", 1).unwrap();
    assert_eq!(start.format, Format::CONSTRUCTED);
    assert_eq!(
        start.decks,
        [list("legacy-jeskai-control"), list("dimir-hogaak")]
    );
}

#[test]
fn no_opponent_deck_plays_the_mirror() {
    let start = start_match("dimir-hogaak", None, "greedy", 1).unwrap();
    assert_eq!(start.decks, [list("dimir-hogaak"), list("dimir-hogaak")]);
}

#[test]
fn a_shared_deck_ignores_the_opponent_deck() {
    let start = start_match("forgetful-fish", Some(RANDOM_DECK), "greedy", 1).unwrap();
    assert_eq!(start.format, Format::shared_deck());
    assert_eq!(start.decks, [list("forgetful-fish"), Vec::new()]);
}

#[test]
fn the_opponent_cannot_play_a_shared_deck_alone() {
    assert!(start_match("legacy-jeskai-control", Some("forgetful-fish"), "greedy", 1).is_err());
}

#[test]
fn random_decks_are_constructed_and_replay_from_the_seed() {
    let mut seen = std::collections::BTreeSet::new();
    let mut mirrors = 0;
    for seed in 0..200 {
        let start = start_match(RANDOM_DECK, Some(RANDOM_DECK), "greedy", seed).unwrap();
        assert_eq!(start.format, Format::CONSTRUCTED);
        let again = start_match(RANDOM_DECK, Some(RANDOM_DECK), "greedy", seed).unwrap();
        assert_eq!(
            start.decks, again.decks,
            "seed {seed} picks different decks"
        );
        let (ours, theirs) = (key_of(&start.decks[0]), key_of(&start.decks[1]));
        seen.insert(ours);
        mirrors += usize::from(ours == theirs);
    }
    let constructed = DECKS
        .iter()
        .filter(|choice| !choice.shared && choice.format.is_none())
        .count();
    assert_eq!(
        seen.len(),
        constructed,
        "some deck is never picked: {seen:?}"
    );
    assert!(
        mirrors < 100,
        "the two random decks are mostly the same: {mirrors} of 200"
    );
}

fn counts(rows: &[(u8, &str)]) -> vellum_protocol::match_play::CardCounts {
    rows.iter()
        .map(|&(count, name)| (count, name.to_owned()))
        .collect()
}

#[test]
fn best_of_three_split_canonicalizes_and_deals_with_a_locked_opponent() {
    use vellum_card_names::names;
    use vellum_cards::CARDS;
    use vellum_protocol::match_play::{DeckSplit, SideboardError};
    use vellum_session::{Seat, match_play::MatchSideboards};

    let opening = start_match("legacy-jeskai-control", None, "greedy", 1).unwrap();
    let drafts = [
        DeckSplit {
            main: counts(&[(59, names::ISLAND), (1, "Fire")]),
            sideboard: counts(&[(4, names::FIRE_ICE)]),
        },
        DeckSplit {
            main: counts(&[(60, names::MOUNTAIN)]),
            sideboard: Vec::new(),
        },
    ];
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    let [our_seat, their_seat, ..] = Seat::ALL;
    let their_fallback = &plans.fallback(their_seat).unwrap().split;
    let main = counts(&[(59, names::ISLAND), (2, "Fire"), (3, "Ice")]);
    let committed = plans
        .validate(our_seat, &main, &[], Some(their_fallback))
        .unwrap();
    assert_eq!(
        committed.split.main,
        counts(&[(5, names::FIRE_ICE), (59, names::ISLAND)])
    );
    assert!(committed.split.sideboard.is_empty());

    let unknown = counts(&[(59, names::ISLAND), (1, "No printed card with this name")]);
    assert!(matches!(
        plans.validate(our_seat, &unknown, &[], None),
        Err(SideboardError::OutsidePool { .. })
    ));
    let ineligible = counts(&[(59, names::ISLAND), (1, names::MOUNTAIN)]);
    assert_eq!(
        plans.validate(our_seat, &ineligible, &[], None),
        Err(SideboardError::OutsidePool {
            name: names::MOUNTAIN.into()
        })
    );
}

#[test]
fn best_of_three_split_fallback_uses_registered_mana_without_editing_drafts() {
    use vellum_card_names::names;
    use vellum_cards::CARDS;
    use vellum_protocol::match_play::DeckSplit;
    use vellum_session::{ReplayFile, Seat, match_play::MatchSideboards};

    let mut opening = start_match("legacy-jeskai-control", None, "greedy", 1).unwrap();
    opening.ante = true;
    opening.decks = vec![
        counts(&[(57, names::ISLAND), (3, names::COUNTERSPELL)]),
        counts(&[(58, names::MOUNTAIN), (2, names::FIRE_ICE)]),
    ];
    opening.sideboards.clear();
    let drafts = [
        DeckSplit {
            main: counts(&[(55, names::ISLAND), (2, names::COUNTERSPELL)]),
            sideboard: counts(&[(1, names::ISLAND)]),
        },
        DeckSplit {
            main: counts(&[(56, names::MOUNTAIN), (2, names::FIRE_ICE)]),
            sideboard: Vec::new(),
        },
    ];
    let registered = opening.clone();
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    let [our_seat, their_seat, ..] = Seat::ALL;
    let ours = plans.fallback(our_seat).unwrap();
    let theirs = plans.fallback(their_seat).unwrap();
    assert_eq!(ours.basic_additions, counts(&[(2, names::ISLAND)]));
    // Fire and Ice ask for the same number of red and blue symbols. Blue comes first.
    assert_eq!(theirs.basic_additions, counts(&[(2, names::ISLAND)]));
    assert_eq!(
        plans
            .pool(our_seat)
            .unwrap()
            .constraints()
            .basic_land_deficit,
        2
    );
    assert_eq!(
        plans
            .validate(
                our_seat,
                &ours.split.main,
                &ours.basic_additions,
                Some(&theirs.split)
            )
            .unwrap(),
        *ours
    );
    assert_eq!(opening, registered);
    assert_eq!(drafts[0].sideboard, counts(&[(1, names::ISLAND)]));

    let alternate = counts(&[(1, names::FOREST), (1, names::PLAINS)]);
    let main = counts(&[
        (2, names::COUNTERSPELL),
        (1, names::FOREST),
        (56, names::ISLAND),
        (1, names::PLAINS),
    ]);
    assert_eq!(
        plans
            .validate(our_seat, &main, &alternate, None)
            .unwrap()
            .basic_additions,
        alternate
    );

    let fallback = [ours, theirs];
    let mut replay = ReplayFile::dealt(&opening);
    replay.decks = fallback
        .iter()
        .map(|plan| plan.split.main.clone())
        .collect();
    replay.sideboards = fallback
        .iter()
        .map(|plan| plan.split.sideboard.clone())
        .collect();
    let (table, _) = replay.setup(&CARDS).unwrap();
    assert_eq!(table.deck_len(our_seat), 60);
    assert_eq!(table.deck_len(their_seat), 60);
}

#[test]
fn best_of_three_split_keeps_all_copies_at_the_deal_limit() {
    use vellum_card_names::names;
    use vellum_cards::CARDS;
    use vellum_protocol::match_play::{DeckSplit, SideboardError};
    use vellum_session::{Seat, match_play::MatchSideboards};

    let opening = start_match("legacy-jeskai-control", None, "greedy", 1).unwrap();
    let [our_seat, their_seat, ..] = Seat::ALL;
    let mut drafts = [
        DeckSplit {
            main: counts(&[(255, names::ISLAND)]),
            sideboard: counts(&[(16, names::ISLAND)]),
        },
        DeckSplit {
            main: counts(&[(60, names::MOUNTAIN)]),
            sideboard: Vec::new(),
        },
    ];
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    let fallback = plans.fallback(our_seat).unwrap();
    assert_eq!(
        fallback.split.main,
        counts(&[(255, names::ISLAND), (1, names::ISLAND)])
    );
    assert_eq!(fallback.split.sideboard, counts(&[(15, names::ISLAND)]));

    let too_large = counts(&[(255, names::ISLAND), (2, names::ISLAND)]);
    let theirs = &plans.fallback(their_seat).unwrap().split;
    assert!(
        plans
            .pool(our_seat)
            .unwrap()
            .validate(&too_large, &[])
            .is_ok()
    );
    assert!(matches!(
        plans.validate(our_seat, &too_large, &[], Some(theirs)),
        Err(SideboardError::Undealable { .. })
    ));
    assert_eq!(
        plans
            .validate(our_seat, &fallback.split.main, &[], Some(theirs))
            .unwrap(),
        *fallback
    );

    drafts[0] = DeckSplit {
        main: too_large,
        sideboard: counts(&[(14, names::ISLAND)]),
    };
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    assert_eq!(plans.fallback(our_seat).unwrap(), fallback);
}

#[test]
fn best_of_three_strategy_keeps_an_eligible_companion() {
    use vellum_card_names::names;
    use vellum_cards::CARDS;
    use vellum_protocol::match_play::DeckSplit;
    use vellum_session::{Seat, match_play::MatchSideboards};

    let [ai, _, ..] = Seat::ALL;
    let mut opening = start_match("legacy-jeskai-control", None, "greedy", 1).unwrap();
    opening.decks = vec![
        counts(&[(30, names::PLAINS), (29, names::ISLAND), (1, names::NEGATE)]),
        counts(&[(56, names::FOREST), (4, names::GRIZZLY_BEARS)]),
    ];
    let mut drafts = [
        DeckSplit {
            main: opening.decks[0].clone(),
            sideboard: counts(&[(1, names::OBLIVION_RING)]),
        },
        DeckSplit {
            main: opening.decks[1].clone(),
            sideboard: Vec::new(),
        },
    ];
    opening.sideboards = drafts.iter().map(|split| split.sideboard.clone()).collect();
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    assert!(
        plans
            .recommend_for_ai(ai)
            .unwrap()
            .split
            .main
            .contains(&(1, names::OBLIVION_RING.into()))
    );

    drafts[0]
        .sideboard
        .push((1, names::LURRUS_OF_THE_DREAM_DEN.into()));
    opening.sideboards[0].clone_from(&drafts[0].sideboard);
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    assert_eq!(plans.recommend_for_ai(ai).as_ref(), plans.fallback(ai));
}

#[test]
fn best_of_three_strategy_uses_public_decks_and_the_legal_overflow_split() {
    use vellum_card_names::names;
    use vellum_cards::CARDS;
    use vellum_protocol::match_play::DeckSplit;
    use vellum_session::{Seat, match_play::MatchSideboards};

    let [ai, human, ..] = Seat::ALL;
    let mut opening = start_match("legacy-jeskai-control", None, "greedy", 1).unwrap();
    opening.decks = vec![
        counts(&[
            (30, names::PLAINS),
            (29, names::ISLAND),
            (1, names::SPELL_PIERCE),
        ]),
        counts(&[(56, names::FOREST), (4, names::GRIZZLY_BEARS)]),
    ];
    opening.sideboards = vec![
        counts(&[(14, names::ISLAND), (1, names::SWORDS_TO_PLOWSHARES)]),
        counts(&[(4, names::PONDER)]),
    ];
    let mut drafts = [
        DeckSplit {
            main: opening.decks[0].clone(),
            sideboard: counts(&[(15, names::ISLAND), (1, names::SWORDS_TO_PLOWSHARES)]),
        },
        DeckSplit {
            main: opening.decks[1].clone(),
            sideboard: opening.sideboards[1].clone(),
        },
    ];
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    let recommendation = plans.recommend_for_ai(ai).unwrap();
    assert_eq!(
        recommendation.split.main,
        counts(&[
            (30, names::ISLAND),
            (30, names::PLAINS),
            (1, names::SWORDS_TO_PLOWSHARES)
        ])
    );
    assert_eq!(
        recommendation.split.sideboard,
        counts(&[(14, names::ISLAND), (1, names::SPELL_PIERCE)])
    );

    let private_main = counts(&[(56, names::FOREST), (4, names::PONDER)]);
    let private_commit = plans.validate(human, &private_main, &[], None).unwrap();
    assert_eq!(
        plans
            .validate(
                ai,
                &recommendation.split.main,
                &[],
                Some(&private_commit.split)
            )
            .unwrap(),
        recommendation
    );
    drafts[1] = private_commit.split;
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    assert_eq!(plans.recommend_for_ai(ai), Some(recommendation));
}

#[test]
fn best_of_three_strategy_retains_the_authorized_mana_shortage_basics() {
    use vellum_card_names::names;
    use vellum_cards::CARDS;
    use vellum_protocol::match_play::DeckSplit;
    use vellum_session::{Seat, match_play::MatchSideboards};

    let [ai, _, ..] = Seat::ALL;
    let mut opening = start_match("legacy-jeskai-control", None, "greedy", 1).unwrap();
    opening.ante = true;
    opening.decks = vec![
        counts(&[(57, names::ISLAND), (3, names::COUNTERSPELL)]),
        counts(&[(56, names::FOREST), (4, names::GRIZZLY_BEARS)]),
    ];
    opening.sideboards.clear();
    let drafts = [
        DeckSplit {
            main: counts(&[(55, names::ISLAND), (2, names::COUNTERSPELL)]),
            sideboard: counts(&[(1, names::ISLAND)]),
        },
        DeckSplit {
            main: opening.decks[1].clone(),
            sideboard: Vec::new(),
        },
    ];
    let plans = MatchSideboards::new(&CARDS, &opening, &drafts).unwrap();
    let recommended = plans.recommend_for_ai(ai).unwrap();
    assert_eq!(recommended.basic_additions, counts(&[(2, names::ISLAND)]));
    assert_eq!(
        recommended.split.main,
        counts(&[(2, names::COUNTERSPELL), (58, names::ISLAND)])
    );
    assert!(recommended.split.sideboard.is_empty());
}

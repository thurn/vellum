use super::*;

#[test]
fn every_shape_has_a_purpose_and_names_are_distinct() {
    for &shape in Shape::ALL {
        assert!(
            Purpose::ALL.iter().any(|p| p.shape() == shape),
            "{shape:?} has no purpose"
        );
    }
    for (i, a) in Purpose::ALL.iter().enumerate() {
        assert!(Shape::ALL.contains(&a.shape()));
        let name = a.name();
        assert!(
            name.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'),
            "{name} is not a lowercase name"
        );
        assert!(
            Purpose::ALL[i + 1..].iter().all(|b| b.name() != name),
            "{name} names two purposes"
        );
    }
}

#[test]
fn a_scry_is_one_record_through_its_run() {
    // The bottom's picks, then the top's: the same purpose, places and count throughout.
    let bottom = Prompt::new(Purpose::Scry)
        .count(3)
        .most(3)
        .places(Place::Bottom, Place::Top)
        .part(Part::First);
    let top = bottom.most(0).part(Part::Second);
    assert_eq!(bottom.shape(), Shape::Split);
    assert_eq!(
        (top.purpose, top.count, top.places),
        (bottom.purpose, 3, bottom.places)
    );
    assert!(bottom.places.iter().all(|p| p.ordered()));
    assert!(!Place::Hand.ordered());
}

/// Every purpose in the order of its number, which the derived `Hash` writes.
const NUMBERED: &[&str] = &[
    "priority",
    "target",
    "choose",
    "discard",
    "cleanup",
    "put-on-bottom",
    "legend-rule",
    "look",
    "search",
    "untap",
    "manifest-dread",
    "exile-cost",
    "combat-damage",
    "trigger-order",
    "scry",
    "arrange",
    "put-back",
    "may",
    "repeat",
    "may-search",
    "move",
    "fateseal",
    "top-or-bottom",
    "mutate",
    "miracle",
    "explore",
    "unless-pays",
    "pay-life",
    "unless-pays-life",
    "x",
    "play-or-draw",
    "mulligan",
    "cast-offer",
    "act",
    "color",
    "creature-type",
    "card-name",
    "card-name-of-kind",
    "replace-word",
    "new-word",
    "divide-damage",
    "distribute-counters",
    "mana",
    "crew",
    "waterbend",
    "convoke",
    "improvise",
    "delve",
    "attack",
    "block",
    "enter-order",
    "pile-order",
    "replace",
    "wish",
    "companion",
    "pay-counters",
    "modes",
    "take-by-type",
    "surveil",
    "return-to-hand-cost",
    "mana-color",
    "may-draw",
    "sacrifice",
    "retarget",
    "exile-other-cost",
    "may-shuffle",
    "opening-hand",
    "room",
    "phyrexian-cost",
    "may-pay",
    "pay-any-counters",
    "replicate",
    "dungeon",
    "enter-as-copy",
    "keep-by-type",
    "proliferate",
    "command-zone",
    "multikicker",
    "learn",
    "fabricate",
    "endure",
    "splice",
    "madness",
    "fight",
    "change-target",
    "pair",
    "blight",
    "remove-counters-among",
    "cost-choice",
    "ring-bearer",
    "saddle",
    "station",
    "attach-which",
    "attach-to",
    "exert",
    "entry-counter",
    "graft",
    "choose-player",
    "basic-land-type",
    "card-type",
    "parity",
    "remove-counter-kind",
    "add-counter-kind",
    "create-token-kind",
    "squad",
    "tap-cost",
    "tap-x",
    "choose-keyword",
    "may-sacrifice",
    "assign-as-unblocked",
    "keep-tapped",
    "amplify",
    "tribute",
    "enlist",
    "keep-by-power",
    "keep-up-to",
    "search-pair",
    "search-different-names",
    "enchant",
    "may-exchange-life",
    "search-zone",
    "dig-alternate",
    "attach",
    "may-damage",
    "attach-each",
    "remove-counter-each",
    "put-counters",
    "unless-discards-at-random",
    "sacrifice-or-discard",
    "separate",
    "choose-pile",
    "behold",
    "anchor",
    "forage",
    "forage-cost",
    "choose-of-color",
    "pay-any-life",
    "may-pay-either",
    "separate-revealed",
    "choose-revealed-pile",
    "form",
    "reveal-for-mana",
    "door",
    "one-of",
    "choose-number",
    "read-ahead",
    "put-or-remove-counter",
    "planeswalker-type",
    "pay-up-to",
    "take-by-cast-type",
    "choose-land-or-nonland",
    "guess-top-card-kind",
    "remove-counters",
    "color-or-colorless",
    "card-to-copy",
    "put-counter-on",
    "untap-cost",
    "search-different-powers",
    "exiled-piles",
    "throw",
    "process",
    "reveal-first-draw",
    "riot",
    "copy-order",
    "copy-target-order",
    "encode-creature",
    "cast-encoded-copy",
    "guess-mana-value",
    "artifact-or-color",
    "may-prevent",
    "reveal-as-enters",
    "keep-exactly",
    "assign-divided",
    "replace-creature-type",
    "new-creature-type",
    "keep-flip",
    "pay-more-for-counters",
    "empower-jace",
    "guess-card-in-hand",
    "may-reveal-hand",
    "flip-again",
    "bid-life",
    "vote",
    "sector",
    "damage-source",
    "nonbasic-land-type",
    "time-travel",
    "may-vote-again",
    "sacrifice-by-power",
    "may-take-damage",
    "blocker-pile",
    "remove-counters-for-reduction",
    "assist-helper",
    "assist-pay",
    "repeated-cost",
    "choose-attachment",
    "land-type",
    "choose-sheets",
    "reroll-dice",
    "sticker-object",
    "choose-sticker",
    "name-position",
    "keep-stickers",
    "choose-letter",
    "direction",
    "ignore-die",
    "die-modifier",
    "adjust-die",
    "die-direction",
    "skip-step",
    "spend-any-type",
    "reroll-stored-dice",
    "unless-mills",
    "tap-any-number",
    "assign-to-defender",
    "exchange-die",
    "exchange-base-stat",
    "damage-share",
    "play-permission",
    "offer-to-use",
];

/// A purpose keeps its number. One added in the middle renumbers every later one, which changes
/// the hash of each game state with such a question pending.
#[test]
fn purposes_keep_their_numbers() {
    let names: Vec<&str> = Purpose::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(
        names, NUMBERED,
        "add a new purpose at the end of `purposes!`, and its name at the end of `NUMBERED`"
    );
}

/// A prompt that names whose vote it asks for is told from every other choice of one thing.
#[test]
fn only_a_vote_of_another_player_names_a_voter() {
    for purpose in [Purpose::Vote, Purpose::Choose, Purpose::ChoosePlayer] {
        assert_eq!(Prompt::new(purpose).vote_of(0).votes_for(), Some(0));
        assert_eq!(Prompt::new(purpose).vote_of(5).votes_for(), Some(5));
        assert_eq!(Prompt::new(purpose).most(1).votes_for(), None);
        assert_eq!(Prompt::new(purpose).count(2).votes_for(), None);
    }
    assert_eq!(Prompt::exile_one_of_own().votes_for(), None);
}

//! Values that an object takes with it as it is copied or enters: the summed power and toughness of
//! a chosen group as a token's copiable values ([`vellum_card::CopyChange::GroupPowerToughness`],
//! [CR 707.9b]), what a spell's own ability sacrificed as the counters it enters with
//! ([`vellum_card::KeywordEffect::RememberSacrificedOnSpell`], [CR 400.7]) or an amount it noted
//! ([`vellum_card::KeywordEffect::NoteNumberOnSpell`]), and a copy of one of two
//! exiled cards with counters for the other ([`vellum_card::Rewrite::CopyOneExilePair`],
//! [CR 614.12a], [CR 614.13a]).
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
//! [CR 614.13a]: https://yawgatog.com/resources/magic-rules/#R61413a
//! [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b

use vellum_card::{Colors, CounterKind, Subtype, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const ANOMALY: &str = names::BENTHIC_ANOMALY;
const HELLKITE: &str = names::GLUTTONOUS_HELLKITE;
const SOULBEAST: &str = names::NAYA_SOULBEAST;
const MIMEOPLASM: &str = names::THE_MIMEOPLASM;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const RUMBLER: &str = names::CHAR_RUMBLER;
const TRISKELION: &str = names::TRISKELION;
const VISIONARY: &str = names::ELVISH_VISIONARY;
const CLONE: &str = names::CLONE;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const REANIMATE: &str = names::REANIMATE;
const RISE: &str = names::RISE_OF_THE_DARK_REALMS;
const RESONATOR: &str = names::STRIONIC_RESONATOR;
const DOUBLE_MAJOR: &str = names::DOUBLE_MAJOR;
const STIFLE: &str = names::STIFLE;
const RAISE_THE_ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
const COUNTERSPELL: &str = props::INSTANT.card;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLUS: CounterKind = CounterKind::PlusOne;

/// Benthic Anomaly in hand with the mana for it.
const ANOMALY_READY: Scenario = Scenario::setup().hand(P0, &[ANOMALY]).battlefield(
    P0,
    &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
);

const GROUPS: &[Scenario] = &[
    ANOMALY_READY
        .titled(
            "Benthic Anomaly's token has the power its model has with counters, and no counters",
        )
        .permanents(P1, &[Permanent::new(BEARS).counters(PLUS, 1)])
        .actions(&[
            ME.casts(ANOMALY),
            Resolve,
            ME.controls(BEARS, 1),
            ME.token_pt(BEARS, 3, 3),
            ME.counters(BEARS, PLUS, 0),
            ME.has_subtype(BEARS, Subtype::Eldrazi, true),
            ME.has_subtype(BEARS, Subtype::Bear, false),
            ME.colored(Zone::Battlefield, BEARS, Colors::NONE),
            // The spell is still there, and resolves after its ability.
            ME.controls(ANOMALY, 0),
            Resolve,
            ME.controls(ANOMALY, 1),
        ]),
    ANOMALY_READY
        .titled("Benthic Anomaly adds up one creature of each opponent and copies either")
        .interaction(&[GIANT, DREADMAW])
        .seats(3)
        .battlefield(P1, &[BEARS, GIANT])
        .battlefield(P2, &[DREADMAW])
        .actions(&[
            ME.casts(ANOMALY),
            Resolve,
            ME.picks(GIANT),
            ME.picks(DREADMAW),
            ME.controls(DREADMAW, 1),
            ME.controls(GIANT, 0),
            ME.token_pt(DREADMAW, 9, 9),
        ]),
    ANOMALY_READY
        .titled("Benthic Anomaly adds a power below zero to the total")
        .interaction(&[RUMBLER])
        .seats(3)
        .battlefield(P1, &[RUMBLER])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(ANOMALY),
            Resolve,
            ME.picks(BEARS),
            ME.token_pt(BEARS, 1, 5),
        ]),
    ANOMALY_READY
        .titled("Benthic Anomaly copies one of several identical tokens once")
        .interaction(&[RAISE_THE_ALARM])
        // A card that creates the token, so that the game knows it.
        .graveyard(P1, &[RAISE_THE_ALARM])
        .permanents(
            P1,
            &[
                Permanent::token(SOLDIER),
                Permanent::token(SOLDIER),
                Permanent::token(SOLDIER),
            ],
        )
        .actions(&[
            ME.casts(ANOMALY),
            Resolve,
            ME.controls(SOLDIER, 1),
            ME.token_pt(SOLDIER, 1, 1),
            THEM.controls(SOLDIER, 3),
        ]),
    ANOMALY_READY
        .titled("Benthic Anomaly creates no token when no opponent controls a creature")
        .actions(&[
            ME.casts(ANOMALY),
            Resolve,
            ME.has_cards(Zone::Battlefield, 7),
            Resolve,
            ME.has_cards(Zone::Battlefield, 8),
        ]),
    ANOMALY_READY
        .titled("Benthic Anomaly's ability resolves although the spell is countered")
        .battlefield(P1, &[BEARS, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(ANOMALY),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, ANOMALY, 1),
            ME.token_pt(BEARS, 2, 2),
        ]),
];

/// Gluttonous Hellkite in hand with the mana for an X of 2.
const HELLKITE_READY: Scenario = Scenario::setup()
    .hand(P0, &[HELLKITE])
    .battlefield(P0, &[SWAMP, MOUNTAIN, FOREST, SWAMP, SWAMP, SWAMP, SWAMP]);

const SACRIFICED: &[Scenario] = &[
    HELLKITE_READY
        .titled("Gluttonous Hellkite counts the creatures sacrificed, not X for each player")
        .interaction(&[GIANT, DREADMAW])
        .battlefield(
            P0,
            &[SWAMP, MOUNTAIN, FOREST, SWAMP, SWAMP, SWAMP, SWAMP, BEARS],
        )
        .battlefield(P1, &[BEARS, GIANT, DREADMAW])
        .actions(&[
            ME.casts(HELLKITE),
            ME.x(2),
            Resolve,
            THEM.picks(BEARS),
            THEM.picks(GIANT),
            ME.controls(BEARS, 0),
            THEM.controls(DREADMAW, 1),
            ME.controls(HELLKITE, 0),
            Resolve,
            ME.counters(HELLKITE, PLUS, 6),
            ME.pt(HELLKITE, 9, 9),
        ]),
    HELLKITE_READY
        .titled("Gluttonous Hellkite cast with an X of 0 enters with no counters")
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(HELLKITE),
            ME.x(0),
            Resolve,
            THEM.controls(BEARS, 1),
            Resolve,
            ME.pt(HELLKITE, 3, 3),
        ]),
    HELLKITE_READY
        .titled("Gluttonous Hellkite's ability has each player sacrifice although it is countered")
        .battlefield(P1, &[BEARS, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(HELLKITE),
            ME.x(2),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, HELLKITE, 1),
            THEM.controls(BEARS, 0),
            ME.controls(HELLKITE, 0),
        ]),
    HELLKITE_READY
        .titled("Gluttonous Hellkite enters with no counters when its ability is countered")
        .interaction(&[STIFLE])
        .battlefield(P1, &[BEARS, ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.casts(HELLKITE),
            ME.x(2),
            THEM.casts(STIFLE),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.pt(HELLKITE, 3, 3),
        ]),
    // "This creature enters with two +1/+1 counters on it for each creature sacrificed this way"
    // is about the spell whose ability it was. A copy of the spell was not cast, so no ability of
    // its own sacrificed anything.
    HELLKITE_READY
        .titled("A copy of Gluttonous Hellkite enters with no counters")
        .interaction(&[DOUBLE_MAJOR])
        .battlefield(
            P0,
            &[
                SWAMP, MOUNTAIN, FOREST, SWAMP, SWAMP, SWAMP, SWAMP, FOREST, ISLAND,
            ],
        )
        .hand(P0, &[HELLKITE, DOUBLE_MAJOR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(HELLKITE),
            ME.x(2),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.casts(DOUBLE_MAJOR),
            Resolve,
            Resolve,
            ME.token_pt(HELLKITE, 3, 3),
            ME.counters(HELLKITE, PLUS, 0),
            Resolve,
            ME.controls(HELLKITE, 2),
            ME.pt(HELLKITE, 5, 5),
            ME.token_pt(HELLKITE, 3, 3),
        ]),
    HELLKITE_READY
        .titled("A copy of Gluttonous Hellkite's ability adds what it sacrifices to the same spell")
        .interaction(&[GIANT, RESONATOR])
        .battlefield(
            P0,
            &[
                SWAMP, MOUNTAIN, FOREST, SWAMP, SWAMP, SWAMP, SWAMP, RESONATOR,
            ],
        )
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            ME.casts(HELLKITE),
            ME.x(1),
            ME.activates(RESONATOR, 0),
            Resolve,
            Resolve,
            THEM.picks(BEARS),
            Resolve,
            THEM.controls(GIANT, 0),
            Resolve,
            ME.counters(HELLKITE, PLUS, 4),
        ]),
    HELLKITE_READY
        .titled("Gluttonous Hellkite has all three players sacrifice")
        .interaction(&[GIANT, DREADMAW])
        .seats(3)
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GIANT, DREADMAW])
        .actions(&[
            ME.casts(HELLKITE),
            ME.x(2),
            Resolve,
            THEM.controls(BEARS, 0),
            Resolve,
            ME.pt(HELLKITE, 9, 9),
        ]),
];

/// Naya Soulbeast in hand with the mana for it.
const SOULBEAST_READY: Scenario = Scenario::setup()
    .hand(P0, &[SOULBEAST])
    .battlefield(P0, &[FOREST; 8]);

const REVEALED: &[Scenario] = &[
    // The spell on top of the third library has {X}{X}{B}{R}{G}, and its X is 0 there.
    SOULBEAST_READY
        .titled("Naya Soulbeast adds the mana values of every player's top card")
        .interaction(&[DREADMAW, HELLKITE])
        .seats(3)
        .library(P0, &[BEARS, ISLAND, ISLAND])
        .library(P1, &[DREADMAW, ISLAND, ISLAND])
        .library(P2, &[HELLKITE, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SOULBEAST),
            ME.controls(SOULBEAST, 0),
            Resolve,
            ME.library_top(&[BEARS]),
            Resolve,
            ME.counters(SOULBEAST, PLUS, 11),
            ME.pt(SOULBEAST, 11, 11),
        ]),
    SOULBEAST_READY
        .titled("Naya Soulbeast dies when only a land and an empty library are there to reveal")
        .library(P0, &[ISLAND, DREADMAW])
        .library(P1, &[])
        .actions(&[
            ME.casts(SOULBEAST),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, SOULBEAST, 1),
        ]),
    SOULBEAST_READY
        .titled("Naya Soulbeast enters with no counters when its ability is countered")
        .interaction(&[STIFLE])
        .library(P0, &[BEARS, ISLAND])
        .library(P1, &[BEARS, ISLAND])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.casts(SOULBEAST),
            THEM.casts(STIFLE),
            Resolve,
            ME.has(Zone::Graveyard, SOULBEAST, 1),
        ]),
    Scenario::new("Naya Soulbeast put onto the battlefield from a graveyard was not cast")
        .interaction(&[REANIMATE])
        .hand(P0, &[REANIMATE])
        .battlefield(P0, &[SWAMP])
        .graveyard(P0, &[SOULBEAST])
        .library(P0, &[BEARS, ISLAND])
        .library(P1, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(REANIMATE),
            Resolve,
            ME.life(12),
            ME.has(Zone::Graveyard, SOULBEAST, 1),
        ]),
    // The copy was not cast, so nothing was noted for it, and the number is the first spell's alone.
    SOULBEAST_READY
        .titled("A copy of Naya Soulbeast enters with no counters")
        .interaction(&[DOUBLE_MAJOR])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, ISLAND,
            ],
        )
        .hand(P0, &[SOULBEAST, DOUBLE_MAJOR])
        .library(P0, &[BEARS, ISLAND])
        .library(P1, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(SOULBEAST),
            Resolve,
            ME.casts(DOUBLE_MAJOR),
            Resolve,
            Resolve,
            ME.controls(SOULBEAST, 0),
            Resolve,
            ME.controls(SOULBEAST, 1),
            ME.pt(SOULBEAST, 4, 4),
        ]),
    SOULBEAST_READY
        .titled("A copy of Naya Soulbeast's ability adds what it reveals to the same spell")
        .interaction(&[RESONATOR])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                RESONATOR,
            ],
        )
        .library(P0, &[BEARS, ISLAND])
        .library(P1, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(SOULBEAST),
            ME.activates(RESONATOR, 0),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.counters(SOULBEAST, PLUS, 8),
        ]),
];

/// The Mimeoplasm in hand with the mana for it.
const MIMEOPLASM_READY: Scenario = Scenario::setup()
    .hand(P0, &[MIMEOPLASM])
    .battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND, ISLAND]);

const PAIRS: &[Scenario] = &[
    MIMEOPLASM_READY
        .titled(
            "The Mimeoplasm copies one of two cards from two graveyards and adds the other's power",
        )
        .interaction(&[GIANT, DREADMAW])
        .graveyard(P0, &[BEARS])
        .graveyard(P1, &[GIANT, DREADMAW])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.picks(DREADMAW),
            ME.picks(DREADMAW),
            ME.controls(DREADMAW, 1),
            ME.counters(DREADMAW, PLUS, 2),
            ME.pt(DREADMAW, 8, 8),
            ME.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, DREADMAW, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
    MIMEOPLASM_READY
        .titled("The Mimeoplasm's controller chooses which of the two it copies")
        .interaction(&[DREADMAW])
        .graveyard(P0, &[BEARS, DREADMAW])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.pt(BEARS, 8, 8),
        ]),
    MIMEOPLASM_READY
        .titled("The Mimeoplasm exiles neither card when its controller declines")
        .interaction(&[DREADMAW])
        .graveyard(P0, &[BEARS, DREADMAW])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, MIMEOPLASM, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, DREADMAW, 1),
        ]),
    MIMEOPLASM_READY
        .titled("The Mimeoplasm can't exile just one creature card")
        .interaction(&[DREADMAW])
        .graveyard(P1, &[DREADMAW, ISLAND])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.has(Zone::Graveyard, MIMEOPLASM, 1),
            THEM.has(Zone::Graveyard, DREADMAW, 1),
        ]),
    MIMEOPLASM_READY
        .titled("The Mimeoplasm also enters with the counters of the card it copies")
        .interaction(&[TRISKELION])
        .graveyard(P0, &[BEARS, TRISKELION])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(TRISKELION),
            ME.counters(TRISKELION, PLUS, 5),
            ME.pt(TRISKELION, 6, 6),
        ]),
    MIMEOPLASM_READY
        .titled("The Mimeoplasm has the enters ability of the card it copies")
        .interaction(&[VISIONARY])
        .graveyard(P0, &[BEARS, VISIONARY])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(VISIONARY),
            ME.pt(VISIONARY, 3, 3),
            Resolve,
            ME.has(Zone::Hand, FOREST, 1),
        ]),
    MIMEOPLASM_READY
        .titled("The Mimeoplasm gets no counters for a power of zero")
        .graveyard(P0, &[BEARS, ORNITHOPTER])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.pt(BEARS, 2, 2),
        ]),
    MIMEOPLASM_READY
        .titled("The Mimeoplasm gets no counters for a power below zero")
        .interaction(&[RUMBLER])
        .graveyard(P0, &[BEARS, RUMBLER])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.pt(BEARS, 2, 2),
            ME.counters(BEARS, PLUS, 0),
        ]),
    // "You can't choose the object that will become that permanent": two others are left.
    Scenario::new("The Mimeoplasm returned from a graveyard exiles two other cards")
        .interaction(&[DREADMAW, REANIMATE])
        .hand(P0, &[REANIMATE])
        .battlefield(P0, &[SWAMP])
        .graveyard(P0, &[MIMEOPLASM, BEARS, DREADMAW, ORNITHOPTER])
        .actions(&[
            ME.casts(REANIMATE),
            ME.targets(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.picks(DREADMAW),
            ME.picks(DREADMAW),
            ME.pt(DREADMAW, 8, 8),
        ]),
    // "You can't choose ... any other object entering or leaving any zone at the same time".
    Scenario::new("The Mimeoplasm can't exile cards that enter at the same time")
        .interaction(&[DREADMAW, RISE])
        .hand(P0, &[RISE])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .graveyard(P0, &[MIMEOPLASM, BEARS])
        .graveyard(P1, &[DREADMAW])
        .actions(&[
            ME.casts(RISE),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(DREADMAW, 1),
            ME.has(Zone::Graveyard, MIMEOPLASM, 1),
        ]),
    // The Clone it copies then applies its own replacement of entering, and the counters are no
    // exception to a copy effect for that to take away (see CR 707.9e).
    MIMEOPLASM_READY
        .titled(
            "The Mimeoplasm copying Clone chooses a creature and keeps the other card's counters",
        )
        .interaction(&[DREADMAW, CLONE])
        .graveyard(P0, &[BEARS, CLONE])
        .battlefield(P1, &[DREADMAW])
        .actions(&[
            ME.casts(MIMEOPLASM),
            Resolve,
            ME.yes(),
            ME.picks(CLONE),
            ME.picks_up_to(DREADMAW),
            ME.controls(DREADMAW, 1),
            ME.pt(DREADMAW, 8, 8),
        ]),
    Scenario::new("Clone copying The Mimeoplasm exiles two cards of its own")
        .interaction(&[DREADMAW, CLONE, ANTHEM])
        .hand(P0, &[CLONE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ANTHEM, MIMEOPLASM])
        .graveyard(P1, &[BEARS, DREADMAW])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(MIMEOPLASM),
            ME.yes(),
            ME.picks(BEARS),
            ME.pt(BEARS, 9, 9),
            ME.controls(MIMEOPLASM, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ANOMALY, GROUPS),
    (HELLKITE, SACRIFICED),
    (SOULBEAST, REVEALED),
    (MIMEOPLASM, PAIRS),
];

//! "For each graveyard with an instant or sorcery card in it, exile target instant or sorcery card
//! from that graveyard. If two or more cards are exiled this way, choose one of them at random and
//! copy it" (Mysterious Stranger): one target of each graveyard that has one, and a copy only when
//! two of them were still there to exile.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::names::{DIVINATION, ISLAND, MOUNTAIN, MYSTERIOUS_STRANGER, SHOCK, TORMODS_CRYPT};

const STRANGER: &str = MYSTERIOUS_STRANGER;

const ONE_OF_EACH_GRAVEYARD: &[Scenario] = &[
    // P1's graveyard has no card to target, so no target is required of it. The two cards exiled
    // are alike, so the outcome is the same whichever is chosen at random.
    Scenario::new("a graveyard with no instant or sorcery card is passed over among three")
        .seats(3)
        .interaction(&[DIVINATION])
        .hand(P0, &[STRANGER])
        .battlefield(P0, &[MOUNTAIN; 4])
        .library(P0, &[ISLAND; 3])
        .graveyard(P0, &[DIVINATION, ISLAND])
        .graveyard(P1, &[ISLAND, STRANGER])
        .graveyard(P2, &[DIVINATION])
        .actions(&[
            ME.casts(STRANGER),
            Resolve,
            ME.targets(DIVINATION),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Exile, DIVINATION, 1),
            ME.has(Zone::Graveyard, ISLAND, 1),
            THEM.has_cards(Zone::Graveyard, 2),
            Player(P2).has(Zone::Exile, DIVINATION, 1),
        ]),
    Scenario::new("one card is chosen where a graveyard has two, and the other stays")
        .interaction(&[DIVINATION, SHOCK])
        .hand(P0, &[STRANGER])
        .battlefield(P0, &[MOUNTAIN; 4])
        .graveyard(P1, &[DIVINATION, SHOCK])
        .actions(&[
            ME.casts(STRANGER),
            Resolve,
            ME.targets(SHOCK),
            Resolve,
            stack(0),
            THEM.has(Zone::Exile, SHOCK, 1),
            THEM.has(Zone::Graveyard, DIVINATION, 1),
        ]),
    // CR 608.2b: "Illegal targets, if any, won't be affected by parts of a resolving spell's
    // effect for which they're illegal." The Crypt exiled the other card, not this ability.
    Scenario::new("one surviving target is exiled with no copy when the other has left")
        .interaction(&[DIVINATION, TORMODS_CRYPT])
        .hand(P0, &[STRANGER])
        .battlefield(P0, &[MOUNTAIN; 4])
        .battlefield(P1, &[TORMODS_CRYPT])
        .graveyard(P0, &[DIVINATION])
        .graveyard(P1, &[DIVINATION])
        .actions(&[
            ME.casts(STRANGER),
            Resolve,
            ME.targets(DIVINATION),
            THEM.activates(TORMODS_CRYPT, 0),
            THEM.targets_player(THEM),
            // Nobody can respond any more, so the Stranger's ability resolves next by itself.
            Resolve,
            stack(0),
            THEM.has(Zone::Exile, DIVINATION, 1),
            ME.has(Zone::Exile, DIVINATION, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("a player may decline to cast the copy of the card chosen at random")
        .interaction(&[DIVINATION])
        .hand(P0, &[STRANGER])
        .battlefield(P0, &[MOUNTAIN; 4])
        .graveyard(P0, &[DIVINATION])
        .graveyard(P1, &[DIVINATION])
        .actions(&[
            ME.casts(STRANGER),
            Resolve,
            ME.targets(DIVINATION),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
            ME.has(Zone::Exile, DIVINATION, 1),
            THEM.has(Zone::Exile, DIVINATION, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(STRANGER, ONE_OF_EACH_GRAVEYARD)];

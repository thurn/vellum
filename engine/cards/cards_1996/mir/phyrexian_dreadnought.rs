// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Dreadnought {1}
//! Artifact Creature — Phyrexian Dreadnought, 12/12
//!
//! Trample
//! When this creature enters, sacrifice it unless you sacrifice any number of creatures with total
//! power 12 or greater.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianDreadnought
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&unless(
        &sacrifice(this()),
        you(),
        Cost::of_parts(&[CostPart::sacrifice_total_power(12)]),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DREADNOUGHT: &str = Card::PhyrexianDreadnought;
    const COLOSSUS: &str = Card::DarksteelColossus;
    const GIANT: &str = Card::HillGiant;
    /// A 0/1.
    const OX: &str = Card::YokedOx;

    pub const SCENARIOS: &[Scenario] = &[
        // 2013-04-15: "If you are unable to sacrifice 12 power worth of creatures, then you cannot
        // choose that option". The Dreadnought is one of them, so it is enough while it is there.
        Scenario::new("Phyrexian Dreadnought may be the one creature sacrificed for itself")
            .battlefield(P0, &[Card::Island])
            .hand(P0, &[DREADNOUGHT])
            .actions(&[
                ME.casts(DREADNOUGHT),
                Resolve,
                Resolve,
                ME.picks_up_to(DREADNOUGHT),
                ME.has(Zone::Graveyard, DREADNOUGHT, 1),
            ]),
        Scenario::new("Phyrexian Dreadnought is sacrificed by a player who declines")
            .interaction(&[COLOSSUS, GIANT])
            .battlefield(P0, &[Card::Island, COLOSSUS, GIANT])
            .hand(P0, &[DREADNOUGHT])
            .actions(&[
                ME.casts(DREADNOUGHT),
                Resolve,
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Graveyard, DREADNOUGHT, 1),
                ME.controls(COLOSSUS, 1),
                ME.controls(GIANT, 1),
            ]),
        // 2004-10-04: "The sacrifices are simultaneous, not one at a time." More power than 12 is
        // allowed, and so is a creature that adds nothing.
        Scenario::new("Phyrexian Dreadnought stays for creatures with more than 12 power")
            .interaction(&[GIANT, OX])
            .battlefield(P0, &[Card::Island, GIANT, GIANT, GIANT, GIANT, GIANT, OX])
            .hand(P0, &[DREADNOUGHT])
            .actions(&[
                ME.casts(DREADNOUGHT),
                Resolve,
                Resolve,
                ME.picks_up_to(GIANT),
                ME.picks_up_to(GIANT),
                ME.picks_up_to(GIANT),
                ME.picks_up_to(GIANT),
                ME.picks_up_to(GIANT),
                ME.picks_up_to(OX),
                ME.done_picking(),
                ME.controls(DREADNOUGHT, 1),
                ME.has(Zone::Graveyard, GIANT, 5),
                ME.has(Zone::Graveyard, OX, 1),
            ]),
        // 2007-07-15: "If the Dreadnought is no longer on the battlefield when the triggered ability
        // resolves, you may still choose either option."
        Scenario::new("Creatures may be sacrificed for a Phyrexian Dreadnought that has left")
            .interaction(&[GIANT, OX, Card::Unsummon])
            .battlefield(
                P0,
                &[Card::Island, Card::Island, GIANT, GIANT, GIANT, GIANT, OX],
            )
            .hand(P0, &[DREADNOUGHT, Card::Unsummon])
            .actions(&[
                ME.casts(DREADNOUGHT),
                Resolve,
                ME.casts(Card::Unsummon),
                ME.targets(DREADNOUGHT),
                Resolve,
                Resolve,
                ME.picks_up_to(GIANT),
                ME.picks_up_to(GIANT),
                ME.picks_up_to(GIANT),
                ME.picks_up_to(GIANT),
                ME.done_picking(),
                ME.controls(OX, 1),
                ME.has(Zone::Graveyard, GIANT, 4),
                ME.has(Zone::Hand, DREADNOUGHT, 1),
            ]),
    ];
}

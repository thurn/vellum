// Generated from the card store by `just card header`: notes go below the end marker.
//! Scab-Clan Giant {4}{R}{G}
//! Creature — Giant Warrior, 4/5
//!
//! When this creature enters, it fights target creature an opponent controls chosen at random.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIRS_AT_RANDOM: TargetSpec = TargetSpec::permanent(Filter::All(&[
    creature(),
    Filter::Whose(&Players::EachOpponent),
]))
.at_random();

pub static CARD: CardDef = Printed::ScabClanGiant
    .abilities(&[when_enters(&fight(this(), target())).target(&THEIRS_AT_RANDOM)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIANT: &str = Card::ScabClanGiant;
    const BEARS: &str = Card::GrizzlyBears;
    const HILL: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Scab-Clan Giant fights the one creature an opponent controls")
            .permanents(P0, &[Permanent::new(Card::Forest); 5])
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[HILL])
            .hand(P0, &[GIANT])
            .actions(&[
                ME.casts(GIANT),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, HILL, 1),
                ME.controls(GIANT, 1),
            ]),
        Scenario::new("Scab-Clan Giant's trigger with no creature to fight does nothing")
            .permanents(P0, &[Permanent::new(Card::Forest); 5])
            .battlefield(P0, &[Card::Mountain, BEARS])
            .hand(P0, &[GIANT])
            .actions(&[ME.casts(GIANT), Resolve, stack(0), ME.controls(GIANT, 1)]),
        Scenario::new("Scab-Clan Giant fights the creature drawn at random, not one chosen")
            .rolls(&[2])
            .permanents(P0, &[Permanent::new(Card::Forest); 5])
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[BEARS, HILL])
            .hand(P0, &[GIANT])
            .actions(&[
                ME.casts(GIANT),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, HILL, 1),
                THEM.has(Zone::Graveyard, BEARS, 0),
            ]),
    ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Last One Standing {1}{B}{R}
//! Sorcery
//!
//! Choose a creature at random, then destroy the rest.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LastOneStanding
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_at_random(permanents(creature())),
        destroy(except_those(&permanents(creature()))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("one of three creatures is left standing")
        .hand(P0, &[Card::LastOneStanding])
        .battlefield(P0, &[Card::Swamp, Card::Mountain, Card::Mountain])
        .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla, Prop::Vanilla])
        .actions(&[
            ME.casts(Card::LastOneStanding),
            Resolve,
            THEM.controls(Prop::Vanilla, 1),
            THEM.has(Zone::Graveyard, Prop::Vanilla, 2),
        ])];
}

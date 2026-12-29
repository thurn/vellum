// Generated from the card store by `just card header`: notes go below the end marker.
//! Sting-Slinger {2}{R}
//! Creature — Goblin Warrior, 3/3
//!
//! {1}{R}, {T}, Blight 1: This creature deals 2 damage to each opponent. (To blight 1, put a -1/-1
//! counter on a creature you control.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingSlinger
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::TAP, CostPart::blight(1)],
    ))
    .effect(&deal_damage_to(each_opponent(), 2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLINGER: &str = Card::StingSlinger;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sting-Slinger deals 2 to each opponent even if blight kills it")
                .seats(3)
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Mountain, Card::Mountain])
                .permanents(
                    P0,
                    &[Permanent::new(SLINGER).counters(CounterKind::MinusOne, 2)],
                )
                .actions(&[
                    ME.activates(SLINGER, 0),
                    ME.has(Zone::Graveyard, SLINGER, 1),
                    Player(P0).life(20),
                    Player(P1).life(18),
                    Player(P2).life(18),
                ]),
        ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Rabble-Rouser {3}{R}
//! Creature — Goblin Shaman, 1/1
//!
//! Bloodthirst 1 (If an opponent was dealt damage this turn, this creature enters with a +1/+1
//! counter on it.)
//! {R}, {T}: Attacking creatures get +X/+0 until end of turn, where X is this creature's power.
// End of the generated card header.
// Provisional (unread 4d8c23b42277, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RabbleRouser
    .abilities(&[
        Ability::bloodthirst(1),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .where_x()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ])),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();

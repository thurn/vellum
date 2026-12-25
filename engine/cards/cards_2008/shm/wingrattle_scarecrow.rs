// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingrattle Scarecrow {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! This creature has flying as long as you control a blue creature.
//! This creature has persist as long as you control a black creature. (When this creature dies, if
//! it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a
//! -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 36e9f776f3fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingrattleScarecrow
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Colors(Colors::BLUE),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Colors(Colors::BLACK),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::persist()])
    .card();

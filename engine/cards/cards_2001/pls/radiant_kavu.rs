// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Kavu {R}{G}{W}
//! Creature — Kavu, 3/3
//!
//! {R}{G}{W}: Prevent all combat damage blue creatures and black creatures would deal this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantKavu
    .abilities(
        &[Ability::activated(Cost::mana(mana("{R}{G}{W}"))).effect(
            &prevent_all_combat_damage(
                permanents(Filter::All(&[
                    creature(),
                    Filter::AnyOf(&[
                        Filter::Colors(Colors::BLUE),
                        Filter::Colors(Colors::BLACK),
                    ]),
                ])),
                PreventSide::By,
            ),
        )],
    )
    .card();

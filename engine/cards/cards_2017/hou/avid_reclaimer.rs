// Generated from the card store by `just card header`: notes go below the end marker.
//! Avid Reclaimer {2}{G}
//! Creature — Human Druid, 2/2
//!
//! {T}: Add {G} or {U}. If you control a Nissa planeswalker, you gain 2 life.
// End of the generated card header.
// Provisional (unread dd9c2f294bdf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvidReclaimer
    .abilities(&[Ability::mana_then(
        Cost::TAP,
        &sequence(&[
            add_mana(
                you(),
                ManaSet {
                    colors: 0b01_0010,
                    amount: 1,
                },
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Subtype(Subtype::Nissa),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 2),
            ),
        ]),
    )])
    .card();

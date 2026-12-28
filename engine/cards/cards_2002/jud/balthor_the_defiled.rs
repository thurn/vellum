// Generated from the card store by `just card header`: notes go below the end marker.
//! Balthor the Defiled {2}{B}{B}
//! Legendary Creature — Zombie Dwarf, 2/2
//!
//! Minion creatures get +1/+1.
//! {B}{B}{B}, Exile Balthor: Each player returns all black and all red creature cards from their
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalthorTheDefiled
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Minion),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(mana("{B}{B}{B}"), &[CostPart::EXILE])).effect(
            &return_to_battlefield(cards_in(
                Zone::Graveyard,
                &each_player(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[
                        Filter::Colors(Colors::BLACK),
                        Filter::Colors(Colors::RED),
                    ]),
                ]),
            )),
        ),
    ])
    .card();

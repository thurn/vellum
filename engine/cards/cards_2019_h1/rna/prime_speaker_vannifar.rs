// Generated from the card store by `just card header`: notes go below the end marker.
//! Prime Speaker Vannifar {2}{G}{U}
//! Legendary Creature — Elf Ooze Wizard, 2/4
//!
//! {T}, Sacrifice another creature: Search your library for a creature card with mana value equal
//! to 1 plus the sacrificed creature's mana value, put that card onto the battlefield, then
//! shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 7ce972c75f53, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimeSpeakerVannifar
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
    ]))
    .as_a_sorcery()
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Plus(
                    1,
                    &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
                )),
            ),
        ]),
        Found::ThatCardOntoBattlefield,
    ))])
    .card();

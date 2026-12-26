// Generated from the card store by `just card header`: notes go below the end marker.
//! Koll, the Forgemaster {R}{W}
//! Legendary Creature — Dwarf Warrior, 2/2
//!
//! Whenever another nontoken creature you control dies, if it was enchanted or equipped, return it
//! to its owner's hand.
//! Creature tokens you control that are enchanted or equipped get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTED_OR_EQUIPPED: Filter =
    Filter::AnyOf(&[Filter::Enchanted { ours: false }, Filter::Equipped]);

pub static CARD: CardDef = Printed::KollTheForgemaster
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::Another(Filter::All(&[
                ENCHANTED_OR_EQUIPPED,
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                ENCHANTED_OR_EQUIPPED,
                Filter::Types(Types::CREATURE),
                Filter::Token,
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

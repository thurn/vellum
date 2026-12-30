// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Chemister {2}{R}
//! Creature — Goblin Wizard, 1/3
//!
//! Haste
//! {R}, {T}: Exile target instant or sorcery card from your graveyard.
//! {1}{R}, {T}, Sacrifice this creature: Cast any number of cards exiled with this creature without
//! paying their mana costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetChemister
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&exile_linked(target())),
        // It is sacrificed to pay the cost, so the cards are those exiled with it as it last was.
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&may_cast_any_number_of_free(you(), exiled_with_this())),
    ])
    .card();

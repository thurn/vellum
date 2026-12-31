// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Coat {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! {0}: Enchanted creature becomes the color or colors of your choice. Activate only once each
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamCoat
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{0}")))
            .effect(&sequence(&[
                Effect::Choice(ChoiceEffect::ChooseColors),
                modify(
                    Objects::AttachedTo,
                    &[Modification::Chosen {
                        kind: ChosenKind::Color,
                        set: true,
                    }],
                    Duration::Indefinite,
                ),
            ]))
            .once_each_turn(),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostcliff Siege {1}{U}{R}
//! Enchantment
//!
//! As this enchantment enters, choose Jeskai or Temur.
//! • Jeskai — Whenever one or more creatures you control deal combat damage to a player, draw a
//! card.
//! • Temur — Creatures you control get +1/+0 and have trample and haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostcliffSiege
    .anchors(&["Jeskai", "Temur"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::combat_damage_batch(
            creature_you_control(),
            Players::EachPlayer,
        ))
        .effect(&draw(you(), 1))
        .anchored(0),
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        })
        .anchored(1),
    ])
    .card();

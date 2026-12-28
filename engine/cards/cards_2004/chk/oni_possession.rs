// Generated from the card store by `just card header`: notes go below the end marker.
//! Oni Possession {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of your upkeep, sacrifice a creature.
//! Enchanted creature gets +3/+3 and has trample.
//! Enchanted creature is a Demon Spirit.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OniPossession
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetSubtype(Subtype::Demon),
                Modification::AddSubtype(Subtype::Spirit),
            ],
        }),
    ])
    .card();

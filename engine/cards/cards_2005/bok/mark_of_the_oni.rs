// Generated from the card store by `just card header`: notes go below the end marker.
//! Mark of the Oni {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! You control enchanted creature.
//! At the beginning of the end step, if you control no Demons, sacrifice this Aura.
// End of the generated card header.
// Phase draft 70006f0fe199: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarkOfTheOni
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Demon),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sacrifice(this())),
    ])
    .card();

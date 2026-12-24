// Generated from the card store by `just card header`: notes go below the end marker.
//! Balefire Liege {2}{R/W}{R/W}{R/W}
//! Creature — Spirit Horror, 2/4
//!
//! Other red creatures you control get +1/+1.
//! Other white creatures you control get +1/+1.
//! Whenever you cast a red spell, this creature deals 3 damage to target player or planeswalker.
//! Whenever you cast a white spell, you gain 3 life.
// End of the generated card header.
// Phase draft a3d725dac01c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefireLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(3)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .effect(&gain_life(you(), 3)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampirism {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card at the beginning of the next turn's upkeep.
//! Enchanted creature gets +1/+1 for each other creature you control.
//! Other creatures you control get -1/-1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);
const EACH_OTHER: Amount = Amount::Count(&Objects::ExceptThose(&permanents(YOUR_CREATURES)));

pub static CARD: CardDef = Printed::Vampirism
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&delay(4)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(&EACH_OTHER, &EACH_OTHER, PtSigns::Plus)],
        }),
        Ability::static_ability(&LayerSpec {
            // Other than the enchanted creature, which an opponent may control.
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(-1, -1)],
        }),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();

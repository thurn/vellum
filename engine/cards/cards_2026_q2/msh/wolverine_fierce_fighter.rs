// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolverine, Fierce Fighter {2}{R}{G}
//! Legendary Creature — Mutant Berserker Hero, 3/5
//!
//! Haste
//! When Wolverine enters, he fights up to one other target creature.
//! If damage would be dealt to Wolverine, instead that damage is dealt, but all other damage
//! already dealt to him is healed.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WolverineFierceFighter
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&fight(this(), target())),
        Ability::replacing(&Replacement::DAMAGE_HEALS_PRIOR),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

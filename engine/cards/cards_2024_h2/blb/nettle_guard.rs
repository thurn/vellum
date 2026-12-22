// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettle Guard {1}{W}
//! Creature — Mouse Soldier, 3/1
//!
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, it gets +0/+2 until end of turn.
//! {1}, Sacrifice this creature: Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NettleGuard
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))
            .first_time_each_turn()
            .valiant()
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(0, 2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::ENCHANTMENT),
            )))
            .effect(&destroy(target())),
    ])
    .card();

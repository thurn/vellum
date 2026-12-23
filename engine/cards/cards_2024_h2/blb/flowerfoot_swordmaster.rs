// Generated from the card store by `just card header`: notes go below the end marker.
//! Flowerfoot Swordmaster {W}
//! Creature — Mouse Soldier, 1/2
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, Mice you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlowerfootSwordmaster
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))
            .first_time_each_turn()
            .valiant()
            .effect(&modify(
                permanents(Filter::All(&[Filter::Subtype(Subtype::Mouse), yours()])),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();

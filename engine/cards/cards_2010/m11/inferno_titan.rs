// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno Titan {4}{R}{R}
//! Creature — Giant, 6/6
//!
//! {R}: This creature gets +1/+0 until end of turn.
//! Whenever this creature enters or attacks, it deals 3 damage divided as you choose among one,
//! two, or three targets.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = deal_divided(3);

pub static CARD: CardDef = Printed::InfernoTitan
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target().range(1, 3))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::any_target().range(1, 3))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

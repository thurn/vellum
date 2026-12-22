// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovod Haunch {W}
//! Artifact — Food Equipment
//!
//! Equipped creature gets +2/+0.
//! {2}, {T}, Sacrifice this Equipment: You gain 3 life.
//! When this Equipment is put into a graveyard from the battlefield, you may pay {1}{W}. If you do,
//! create two 1/1 white Dog creature tokens.
//! Equip {2}
// End of the generated card header.
// Phase draft bd51a51f285d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Krovod Haunch
static DOG: CardDef = Token::DogToken.card();

pub static CARD: CardDef = Printed::KrovodHaunch
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{1}{W}")),
            if_then(if_you_do(), &create_tokens(you(), &DOG, 2)),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&DOG]);

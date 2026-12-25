// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Bonebrute {2}{B}
//! Creature — Skeleton Beast, 6/2
//!
//! Menace
//! When this creature enters, target opponent creates two 1/1 white Dog creature tokens.
//! When this creature dies, each opponent loses 3 life.
//! Disguise {1}{B}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hunted Bonebrute
use vellum_card::SpecIx;
static DOG: CardDef = Token::DogToken.card();

pub static CARD: CardDef = Printed::HuntedBonebrute
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(Players::Target(SpecIx::new(0)), &DOG, 2)),
        Ability::triggered(&Trigger::DIES).effect(&lose_life(each_opponent(), 3)),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{B}")))])
    .card()
    .creating(&[&DOG]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Thrash {2}{B}{R}{G}
//! Creature — Lizard Warrior, 4/4
//!
//! When this creature dies, you may pay {2}. If you do, return another target creature card from
//! your graveyard to your hand.
// End of the generated card header.
// Phase draft 21daa6d968b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionThrash
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &return_to_hand(target())),
        ]))])
    .card();

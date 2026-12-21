// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Taskmaster {1}{B}
//! Creature — Zombie, 2/3
//!
//! This creature enters tapped.
//! Whenever this creature attacks, you may pay {2}{B}. If you do, return target creature card from
//! your graveyard to your hand.
// End of the generated card header.
// Phase draft 769077389323: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalTaskmaster
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{2}{B}")),
                if_then(if_you_do(), &return_to_hand(target())),
            ])),
    ])
    .card();

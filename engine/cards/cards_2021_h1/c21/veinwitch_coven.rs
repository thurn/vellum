// Generated from the card store by `just card header`: notes go below the end marker.
//! Veinwitch Coven {2}{B}
//! Creature — Vampire Warlock, 3/3
//!
//! Menace
//! Whenever you gain life, you may pay {B}. If you do, return target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Phase draft ceec7b060eca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeinwitchCoven
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{B}")),
            if_then(if_you_do(), &return_to_hand(target())),
        ]))])
    .card();

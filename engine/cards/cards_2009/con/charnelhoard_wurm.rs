// Generated from the card store by `just card header`: notes go below the end marker.
//! Charnelhoard Wurm {4}{B}{R}{G}
//! Creature — Wurm, 6/6
//!
//! Trample
//! Whenever this creature deals damage to an opponent, you may return target card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 50bf1c477b14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CharnelhoardWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .card();

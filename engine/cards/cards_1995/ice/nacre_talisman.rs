// Generated from the card store by `just card header`: notes go below the end marker.
//! Nacre Talisman {2}
//! Artifact
//!
//! Whenever a player casts a white spell, you may pay {3}. If you do, untap target permanent.
// End of the generated card header.
// Phase draft ac6ce938066e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NacreTalisman
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::WHITE),
    ))
    .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
    .effect(&sequence(&[
        may_pay(you(), mana("{3}")),
        if_then(if_you_do(), &Effect::Untap(target())),
    ]))])
    .card();

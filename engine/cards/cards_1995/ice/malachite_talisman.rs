// Generated from the card store by `just card header`: notes go below the end marker.
//! Malachite Talisman {2}
//! Artifact
//!
//! Whenever a player casts a green spell, you may pay {3}. If you do, untap target permanent.
// End of the generated card header.
// Provisional (unread 52439878958b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalachiteTalisman
    .abilities(&[Ability::triggered(&Trigger::casts(
        each_player(),
        Filter::Colors(Colors::GREEN),
    ))
    .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
    .effect(&sequence(&[
        may_pay(you(), mana("{3}")),
        if_then(if_you_do(), &Effect::Untap(target())),
    ]))])
    .card();

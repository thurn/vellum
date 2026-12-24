// Generated from the card store by `just card header`: notes go below the end marker.
//! Surgespanner {2}{U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Whenever this creature becomes tapped, you may pay {1}{U}. If you do, return target permanent to
//! its owner's hand.
// End of the generated card header.
// Provisional (unread 3c7378d4d55a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Surgespanner
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}{U}")),
            if_then(if_you_do(), &return_to_hand(target())),
        ]))])
    .card();

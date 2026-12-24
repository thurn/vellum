// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyrant of Valakut {5}{R}{R}
//! Creature — Dragon, 5/4
//!
//! Surge {3}{R}{R} (You may cast this spell for its surge cost if you or a teammate has cast
//! another spell this turn.)
//! Flying
//! When this creature enters, if its surge cost was paid, it deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread decc73254e56, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyrantOfValakut
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Surge))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3))])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{3}{R}{R}"))])
    .card();

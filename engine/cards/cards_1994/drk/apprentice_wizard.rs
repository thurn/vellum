// Generated from the card store by `just card header`: notes go below the end marker.
//! Apprentice Wizard {1}{U}{U}
//! Creature — Human Wizard, 0/1
//!
//! {U}, {T}: Add {C}{C}{C}.
// End of the generated card header.
// Provisional (unread c994ea686b40, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApprenticeWizard
    .abilities(&[Ability::mana(
        Cost::of(mana("{U}"), &[CostPart::TAP]),
        ManaSet::of(ManaColor::Colorless, 3),
    )])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Spring
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {T}, Sacrifice this land: Add {W}{B}.
// End of the generated card header.
// Provisional (unread eb8682e39a93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientSpring
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::mana_of(
            tap_and_sacrifice(),
            &[Term::one(ManaColor::White), Term::one(ManaColor::Black)],
        ),
    ])
    .card();

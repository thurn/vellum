// Generated from the card store by `just card header`: notes go below the end marker.
//! Auton Soldier {4}{U}{U}
//! Artifact Creature — Alien Soldier, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it isn't
//! legendary, is an artifact in addition to its other types, and has myriad. (Whenever it attacks,
//! for each opponent other than defending player, you may create a token copy that's tapped and
//! attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AutonSoldier
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &creature(),
        Some(ExceptIx::new(0)),
    ))])
    .grants(&[Ability::myriad()])
    .excepts(&[CopyException(&[
        CopyChange::WithoutSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddCardTypes(Types::ARTIFACT),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .card();

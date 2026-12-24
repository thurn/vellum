// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Factory
//! Land — Urza's
//!
//! {T}: Add {C}.
//! {7}, {T}: Create a 2/2 colorless Assembly-Worker artifact creature token.
// End of the generated card header.
// Provisional (unread 0fe087c19ab3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Urza's Factory
static ASSEMBLY_WORKER: CardDef = Token::AssemblyWorkerToken.card();

pub static CARD: CardDef = Printed::UrzasFactory
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{7}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ASSEMBLY_WORKER,
            1,
        )),
    ])
    .card()
    .creating(&[&ASSEMBLY_WORKER]);

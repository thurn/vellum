// Generated from the card store by `just card header`: notes go below the end marker.
//! Junktown
//! Land
//!
//! {T}: Add {C}.
//! {4}{R}, {T}, Sacrifice this land: Create three Junk tokens. (They're artifacts with "{T},
//! Sacrifice this token: Exile the top card of your library. You may play that card this turn.
//! Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 46e0861a76b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

pub static CARD: CardDef = Printed::Junktown
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&create_tokens(you(), &JUNK, 3)),
    ])
    .card()
    .creating(&[&JUNK]);

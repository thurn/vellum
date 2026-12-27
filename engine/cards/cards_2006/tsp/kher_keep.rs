// Generated from the card store by `just card header`: notes go below the end marker.
//! Kher Keep
//! Legendary Land
//!
//! {T}: Add {C}.
//! {1}{R}, {T}: Create a 0/1 red Kobold creature token named Kobolds of Kher Keep.
// End of the generated card header.
// Provisional (unread 61a0e71e8fb7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kher Keep
static KOBOLDS_OF_KHER_KEEP: CardDef = Token::KoboldsOfKherKeep.card();

pub static CARD: CardDef = Printed::KherKeep
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &KOBOLDS_OF_KHER_KEEP,
            1,
        )),
    ])
    .card()
    .creating(&[&KOBOLDS_OF_KHER_KEEP]);

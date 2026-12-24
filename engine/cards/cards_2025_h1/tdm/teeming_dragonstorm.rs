// Generated from the card store by `just card header`: notes go below the end marker.
//! Teeming Dragonstorm {3}{W}
//! Enchantment
//!
//! When this enchantment enters, create two 2/2 white Soldier creature tokens.
//! When a Dragon you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Teeming Dragonstorm
static SOLDIER: CardDef = Token::SoldierTokenW22.card();

const DRAGON_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
);

pub static CARD: CardDef = Printed::TeemingDragonstorm
    .abilities(&[
        when_enters(&create_tokens(you(), &SOLDIER, 2)),
        Ability::triggered(&DRAGON_ENTERS).effect(&return_to_hand(this())),
    ])
    .card()
    .creating(&[&SOLDIER]);

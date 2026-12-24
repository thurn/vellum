// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Warden {3}{B}{B}
//! Artifact Creature — Necron, 3/2
//!
//! Phalanx Commander — When this creature enters, create two tapped 2/2 black Necron Warrior
//! artifact creature tokens.
//! Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread a23e28d447ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Royal Warden
static NECRON_WARRIOR: CardDef = Token::NecronWarriorToken.card();

pub static CARD: CardDef = Printed::RoyalWarden
    .abilities(&[
        when_enters(&create_tapped_tokens(you(), &NECRON_WARRIOR, 2)),
        Ability::unearth(mana("{3}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Phalanx Commander")])
    .card()
    .creating(&[&NECRON_WARRIOR]);

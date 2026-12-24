// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Scythe {3}
//! Artifact — Vehicle, 3/1
//!
//! Flying
//! Invasion Beams — When this Vehicle enters, create a 2/2 black Necron Warrior artifact creature
//! token.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 67dc5b4f1f5f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Night Scythe
static NECRON_WARRIOR: CardDef = Token::NecronWarriorToken.card();

pub static CARD: CardDef = Printed::NightScythe
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &NECRON_WARRIOR, 1)),
        Ability::crew(2),
    ])
    .flavor_words(&[FlavorWord::new(0, "Invasion Beams")])
    .card()
    .creating(&[&NECRON_WARRIOR]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Recon Craft Theta {4}
//! Artifact — Vehicle, 4/4
//!
//! Flying
//! When this Vehicle enters, create a 0/0 blue Alien creature token. Put a +1/+1 counter on it.
//! Whenever this Vehicle attacks, proliferate. (Choose any number of permanents and/or players,
//! then give each another counter of each kind already there.)
//! Crew 2
// End of the generated card header.
// Provisional (unread fdf3bf222b25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Recon Craft Theta
static ALIEN: CardDef = Token::AlienToken.card();

pub static CARD: CardDef = Printed::ReconCraftTheta
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &ALIEN, 1),
            add_counters(those(), CounterKind::PlusOne, 1),
        ])),
        whenever_attacks(&Effect::Proliferate),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&ALIEN]);

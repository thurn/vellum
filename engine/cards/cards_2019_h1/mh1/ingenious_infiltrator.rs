// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Infiltrator {2}{U}{B}
//! Creature — Vedalken Ninja, 2/3
//!
//! Ninjutsu {U}{B} ({U}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever a Ninja you control deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread 964bb90185cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::IngeniousInfiltrator
    .abilities(&[
        Ability::ninjutsu(mana("{U}{B}")),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Ninja),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Smaug the Impenetrable {5}{B}{R}
//! Legendary Creature — Dragon, 8/7
//!
//! Flying, indestructible, haste
//! Whenever Smaug is dealt noncombat damage, create that many Treasure tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{DamageTaker, Dealing, Subject, TriggerEvent};

const DEALT_NONCOMBAT: Trigger = Trigger::of(
    TriggerEvent::IsDealtDamage {
        to: DamageTaker::Permanent,
        dealing: Dealing::Noncombat,
    },
    Subject::This,
);

pub static CARD: CardDef = Printed::SmaugTheImpenetrable
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::INDESTRUCTIBLE),
    )
    .abilities(&[
        Ability::triggered(&DEALT_NONCOMBAT).effect(&create_tokens_arriving(
            you(),
            &TREASURE,
            Amount::Carried,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&TREASURE]);

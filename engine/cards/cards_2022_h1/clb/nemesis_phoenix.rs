// Generated from the card store by `just card header`: notes go below the end marker.
//! Nemesis Phoenix {3}{R}{R}
//! Creature — Phoenix, 4/2
//!
//! Flying
//! {2}{R}: Return this card from your graveyard to the battlefield tapped and attacking. Activate
//! only during the declare attackers step and only if you're attacking two or more opponents.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Attacking, Defenders, PutOnto};

pub static CARD: CardDef = Printed::NemesisPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .only_if(&Condition::DeclareAttackersWithMultipleDefenders)
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: Some(Attacking::Players(Defenders::EachOpponent)),
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

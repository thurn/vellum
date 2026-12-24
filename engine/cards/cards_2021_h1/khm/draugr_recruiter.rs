// Generated from the card store by `just card header`: notes go below the end marker.
//! Draugr Recruiter {3}{B}
//! Creature — Zombie Cleric, 3/3
//!
//! Boast — {3}{B}: Return target creature card from your graveyard to your hand. (Activate only if
//! this creature attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 0ebd089d16cd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraugrRecruiter
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{B}")))
        .boast()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();

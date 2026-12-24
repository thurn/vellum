// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotten Reunion {B}
//! Instant
//!
//! Exile up to one target card from a graveyard. Create a 2/2 black Zombie creature token with
//! decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
//! Flashback {1}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 5d23849a887a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

pub static CARD: CardDef = Printed::RottenReunion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(you(), &ZOMBIE_DECAYED, 1),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);

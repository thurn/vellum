// Generated from the card store by `just card header`: notes go below the end marker.
//! Bottle-Cap Blast {4}{R}
//! Instant
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! Bottle-Cap Blast deals 5 damage to any target. If excess damage was dealt to a permanent this
//! way, create that many tapped Treasure tokens. (They're artifacts with "{T}, Sacrifice this
//! token: Add one mana of any color.")
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::BottleCapBlast
    .keywords(Keywords::IMPROVISE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(5),
            create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::ExcessDamage(target()),
                Arrival::TAPPED,
            ),
        ]))])
    .card()
    .creating(&[&TREASURE]);

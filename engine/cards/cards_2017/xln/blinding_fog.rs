// Generated from the card store by `just card header`: notes go below the end marker.
//! Blinding Fog {2}{G}
//! Instant
//!
//! Prevent all damage that would be dealt to creatures this turn. Creatures you control gain
//! hexproof until end of turn. (They can't be the targets of spells or abilities your opponents
//! control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindingFog
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_all_damage(permanents(creature())),
        modify(
            permanents(creature_you_control()),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();

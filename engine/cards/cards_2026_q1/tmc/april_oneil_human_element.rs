// Generated from the card store by `just card header`: notes go below the end marker.
//! April O'Neil, Human Element {3}{U}
//! Legendary Creature — Human Detective, 2/5
//!
//! Whenever a player casts an artifact, instant, or sorcery spell, you create a Mutagen token.
//! (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature.
//! Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 077de258bf4f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::AprilOneilHumanElement
    .abilities(&[Ability::triggered(
        &const {
            Trigger::casts(
                each_player(),
                Filter::Types(Types::ARTIFACT.union(Types::INSTANT).union(Types::SORCERY)),
            )
        },
    )
    .effect(&create_tokens(you(), &MUTAGEN, 1))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&MUTAGEN]);

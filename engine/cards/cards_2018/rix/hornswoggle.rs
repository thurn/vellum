// Generated from the card store by `just card header`: notes go below the end marker.
//! Hornswoggle {2}{U}
//! Instant
//!
//! Counter target creature spell. You create a Treasure token. (It's an artifact with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 5b656b2eeddf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::Hornswoggle
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(you(), &TREASURE, 1),
        ]))])
    .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::Stop])])
    .card()
    .creating(&[&TREASURE]);

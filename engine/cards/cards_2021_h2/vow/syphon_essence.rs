// Generated from the card store by `just card header`: notes go below the end marker.
//! Syphon Essence {2}{U}
//! Instant
//!
//! Counter target creature or planeswalker spell. Create a Blood token. (It's an artifact with
//! "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread a7839ea18ef1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::SyphonEssence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(you(), &BLOOD, 1),
        ]))])
    .card()
    .creating(&[&BLOOD]);

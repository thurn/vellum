// Generated from the card store by `just card header`: notes go below the end marker.
//! Reduce to Memory {1}{W}{W}
//! Sorcery — Lesson
//!
//! Exile target nonland permanent. Its controller creates a 3/2 red and white Spirit creature
//! token.
// End of the generated card header.
// Provisional (unread ad3fe9c09449, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Reduce to Memory
static SPIRIT: CardDef = Token::SpiritTokenWr.card();

pub static CARD: CardDef = Printed::ReduceToMemory
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(controller_of(nth_target(0)), &SPIRIT, 1),
        ]))])
    .card()
    .creating(&[&SPIRIT]);

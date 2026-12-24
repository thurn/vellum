// Generated from the card store by `just card header`: notes go below the end marker.
//! Geist Snatch {2}{U}{U}
//! Instant
//!
//! Counter target creature spell. Create a 1/1 blue Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread b4c1fe9040a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Geist Snatch
static SPIRIT: CardDef = Token::SpiritTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GeistSnatch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(you(), &SPIRIT, 1),
        ]))])
    .card()
    .creating(&[&SPIRIT]);

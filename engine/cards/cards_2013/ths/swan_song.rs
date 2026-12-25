// Generated from the card store by `just card header`: notes go below the end marker.
//! Swan Song {U}
//! Instant
//!
//! Counter target enchantment, instant, or sorcery spell. Its controller creates a 2/2 blue Bird
//! creature token with flying.
// End of the generated card header.
// Provisional (unread 439a22507a34, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Swan Song
static BIRD: CardDef = Token::BirdTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SwanSong
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::INSTANT),
                Filter::Types(Types::SORCERY),
            ]),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(controller_of(nth_target(0)), &BIRD, 1),
        ]))])
    .card()
    .creating(&[&BIRD]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Lace with Moonglove {2}{G}
//! Instant
//!
//! Target creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature
//! is enough to destroy that creature.)
//! Draw a card.
// End of the generated card header.
// Phase draft dd2f475ef157: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaceWithMoonglove
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Tanglecord {2}
//! Artifact Creature — Wall, 0/6
//!
//! Defender
//! {G}: This creature gains reach until end of turn. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (unread 3b5fc1a349ad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfTanglecord
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

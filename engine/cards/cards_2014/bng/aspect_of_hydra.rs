// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspect of Hydra {G}
//! Instant
//!
//! Target creature gets +X/+X until end of turn, where X is your devotion to green. (Each {G} in
//! the mana costs of permanents you control counts toward your devotion to green.)
// End of the generated card header.
// Provisional (unread 343dbb1e3b5d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AspectOfHydra
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::GREEN,
                },
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::GREEN,
                },
            )],
            Duration::EndOfTurn,
        ))])
    .card();

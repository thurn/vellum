// Generated from the card store by `just card header`: notes go below the end marker.
//! Blim, Comedic Genius {2}{B}{R}
//! Legendary Creature — Imp, 4/3
//!
//! Flying
//! Whenever Blim deals combat damage to a player, that player gains control of target permanent you
//! control. Then each player loses life and discards cards equal to the number of permanents they
//! control but don't own.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanents they control but don't own", of the player the instruction is on.
const NOT_THEIRS: Amount = Amount::Count(&permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::Not(&Filter::OwnedByController),
));

pub static CARD: CardDef = Printed::BlimComedicGenius
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::permanent(Filter::Whose(&Players::You)))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ControlBy(&Players::ThatPlayer)],
                    Duration::Indefinite,
                ),
                for_each_player(
                    each_player(),
                    &Effect::LoseLife {
                        player: that_player(),
                        amount: NOT_THEIRS,
                    },
                ),
                Effect::Discard {
                    player: each_player(),
                    count: NOT_THEIRS,
                },
            ])),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Terisian Mindbreaker {7}
//! Artifact Creature — Juggernaut, 6/4
//!
//! Whenever this creature attacks, defending player mills half their library, rounded up.
//! Unearth {1}{U}{U}{U} ({1}{U}{U}{U}: Return this card from your graveyard to the battlefield. It
//! gains haste. Exile it at the beginning of the next end step or if it would leave the
//! battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerisianMindbreaker
    .abilities(&[
        whenever_attacks(&Effect::Mill {
            player: defending_player(),
            count: Amount::Half {
                of: &Amount::Count(&library_of(&Players::DefendingPlayer)),
                round_up: true,
            },
        }),
        Ability::unearth(mana("{1}{U}{U}{U}"), 2),
        Ability::unearth_exile(),
    ])
    .card();

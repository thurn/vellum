// Generated from the card store by `just card header`: notes go below the end marker.
//! The Belligerent {2}{U}{R}
//! Legendary Artifact — Vehicle, 5/5
//!
//! Whenever The Belligerent attacks, create a Treasure token. Until end of turn, you may look at
//! the top card of your library any time, and you may play lands and cast spells from the top of
//! your library.
//! Crew 3
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "Create a Treasure token. Until end of turn, you may look at the top card of your library any
/// time, and you may play lands and cast spells from the top of your library."
static ATTACK: Effect = sequence(&[
    create_tokens(you(), &TREASURE, 1),
    change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ),
    change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ),
    change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::TheBelligerent
    .abilities(&[whenever_attacks(&ATTACK), Ability::crew(3)])
    .card()
    .creating(&[&TREASURE]);

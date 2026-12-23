// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwenom, Remorseless {3}{B}{B}
//! Legendary Creature — Symbiote Spider Hero, 4/4
//!
//! Deathtouch, lifelink
//! Whenever Gwenom attacks, until end of turn, you may look at the top card of your library any
//! time and you may play cards from the top of your library. If you cast a spell this way, pay life
//! equal to its mana value rather than pay its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Until end of turn, you may look at the top card of your library any time and you may play
/// cards from the top of your library."
static PLAY_FROM_THE_TOP: Effect = sequence(&[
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
                pay_life: true,
            },
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::GwenomRemorseless
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[whenever_attacks(&PLAY_FROM_THE_TOP)])
    .card();

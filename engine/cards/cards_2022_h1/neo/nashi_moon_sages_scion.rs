// Generated from the card store by `just card header`: notes go below the end marker.
//! Nashi, Moon Sage's Scion {1}{B}{B}
//! Legendary Creature — Rat Ninja, 3/2
//!
//! Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever Nashi deals combat damage to a player, exile the top card of each player's library.
//! Until end of turn, you may play one of those cards. If you cast a spell this way, pay life equal
//! to its mana value rather than paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NashiMoonSagesScion
    .abilities(&[
        Ability::ninjutsu(mana("{3}{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&Players::EachPlayer, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().pay_life_mana_value().once(),
            ),
        ])),
    ])
    .card();

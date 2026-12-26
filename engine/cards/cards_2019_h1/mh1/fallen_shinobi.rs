// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallen Shinobi {3}{U}{B}
//! Creature — Zombie Ninja, 5/4
//!
//! Ninjutsu {2}{U}{B} ({2}{U}{B}, Return an unblocked attacker you control to hand: Put this card
//! onto the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, that player exiles the top two cards of
//! their library. Until end of turn, you may play those cards without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallenShinobi
    .abilities(&[
        Ability::ninjutsu(mana("{2}{U}{B}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&Players::ThatPlayer, 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().free(),
            ),
        ])),
    ])
    .card();

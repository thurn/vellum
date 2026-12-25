// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuskeri Firewalker {2}{R}
//! Creature — Human Berserker, 3/2
//!
//! Boast — {1}: Exile the top card of your library. You may play that card this turn. (Activate
//! only if this creature attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread 12311a6d1134, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuskeriFirewalker
    .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
        .boast()
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ]))])
    .card();

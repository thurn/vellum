// Generated from the card store by `just card header`: notes go below the end marker.
//! Daxos of Meletis {1}{W}{U}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Daxos can't be blocked by creatures with power 3 or greater.
//! Whenever Daxos deals combat damage to a player, exile the top card of that player's library. You
//! gain life equal to that card's mana value. Until end of turn, you may cast that card and you may
//! spend mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaxosOfMeletis
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_least(3)),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&that_player(), 1)),
            Effect::GainLife {
                player: you(),
                amount: Amount::ManaValue(those()),
            },
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.any_color(),
            ),
        ])),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Karai, Future of the Foot {1}{W}{B}
//! Legendary Creature — Human Ninja, 3/3
//!
//! Sneak {2}{W}{B} (You may cast this spell for {2}{W}{B} if you also return an unblocked attacker
//! you control to hand during the declare blockers step. She enters tapped and attacking.)
//! Whenever Karai deals combat damage to a player, return target creature card from your graveyard
//! to your hand. If her sneak cost was paid this turn, instead return that card to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaraiFutureOfTheFoot
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            // The spell became this permanent in the turn it was cast, so its sneak cost was paid
            // this turn if it was paid at all and this entered this turn.
            .effect(&if_else(
                Condition::All(&[
                    Condition::Paid(CastingKind::Sneak),
                    Condition::EnteredThisTurn(Objects::This),
                ]),
                &return_to_battlefield(target()),
                &return_to_hand(target()),
            )),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{2}{W}{B}"))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollow Specter {1}{B}{B}
//! Creature — Specter, 2/2
//!
//! Flying
//! Whenever this creature deals combat damage to a player, you may pay {X}. If you do, that player
//! reveals X cards from their hand and you choose one of them. That player discards that card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HollowSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may_pay(you(), mana("{X}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    Effect::ChooseCards {
                        player: that_player(),
                        among: hand_of(&that_player()),
                        count: Amount::ThatMany,
                        limit: PickLimit::Exactly,
                        prompt: Prompt::new(Purpose::Choose),
                    },
                    reveal(those()),
                    choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
                    discard_cards(those()),
                ]),
            ),
        ])),
    ])
    .card();

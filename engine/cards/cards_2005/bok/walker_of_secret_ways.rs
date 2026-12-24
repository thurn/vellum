// Generated from the card store by `just card header`: notes go below the end marker.
//! Walker of Secret Ways {2}{U}
//! Creature — Human Ninja, 1/2
//!
//! Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, look at that player's hand.
//! {1}{U}: Return target Ninja you control to its owner's hand. Activate only during your turn.
// End of the generated card header.
// Provisional (unread 6b7f76146cb8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkerOfSecretWays
    .abilities(&[
        Ability::ninjutsu(mana("{1}{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&look_at(you(), hand_of(&that_player()))),
        Ability::activated(Cost::mana(mana("{1}{U}")))
            .during_your_turn()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Ninja),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

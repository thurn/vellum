// Generated from the card store by `just card header`: notes go below the end marker.
//! Repeating Barrage {1}{R}{R}
//! Sorcery
//!
//! Repeating Barrage deals 3 damage to any target.
//! Raid — {3}{R}{R}: Return this card from your graveyard to your hand. Activate only if you
//! attacked this turn.
// End of the generated card header.
// Provisional (unread 09a215f18f63, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepeatingBarrage
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::mana(mana("{3}{R}{R}")))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

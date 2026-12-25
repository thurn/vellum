// Generated from the card store by `just card header`: notes go below the end marker.
//! Skarrgan Firebird {4}{R}{R}
//! Creature — Phoenix, 3/3
//!
//! Bloodthirst 3 (If an opponent was dealt damage this turn, this creature enters with three +1/+1
//! counters on it.)
//! Flying
//! {R}{R}{R}: Return this card from your graveyard to your hand. Activate only if an opponent was
//! dealt damage this turn.
// End of the generated card header.
// Provisional (unread 87b87d7eb21d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkarrganFirebird
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::bloodthirst(3),
        Ability::activated(Cost::mana(mana("{R}{R}{R}")))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachOpponent, Tally::DealtDamage, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

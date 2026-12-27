// Generated from the card store by `just card header`: notes go below the end marker.
//! Runeflare Trap {4}{R}{R}
//! Instant — Trap
//!
//! If an opponent drew three or more cards this turn, you may pay {R} rather than pay this spell's
//! mana cost.
//! Runeflare Trap deals damage to target player equal to the number of cards in that player's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneflareTrap
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::player())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Count(&hand_of(&target_player())),
        })])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ),
        mana("{R}"),
        &[],
    )])
    .card();

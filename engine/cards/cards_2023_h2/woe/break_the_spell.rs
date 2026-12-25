// Generated from the card store by `just card header`: notes go below the end marker.
//! Break the Spell {W}
//! Instant
//!
//! Destroy target enchantment. If a permanent you controlled or a token was destroyed this way,
//! draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakTheSpell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT)))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Any(&[
                    Condition::AnyWasControlledBy(those(), &Players::You),
                    Condition::Token(those()),
                ]),
                &draw(you(), 1),
            ),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Feed the Cauldron {2}{B}
//! Instant
//!
//! Destroy target creature with mana value 3 or less. If it's your turn, create a Food token. (It's
//! an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 5c132a5d2840, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::FeedTheCauldron
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::TurnOf(Players::You),
                &create_tokens(you(), &FOOD, 1),
            ),
        ]))])
    .card()
    .creating(&[&FOOD]);

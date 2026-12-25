// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin's Binding {2}{U}
//! Instant
//!
//! Devoid (This card has no color.)
//! Return target nonland permanent you don't control to its owner's hand.
//! Whenever you cast a colorless spell with mana value 7 or greater, you may exile this card from
//! your graveyard. When you do, return each nonland permanent you don't control to its owner's
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Nonland permanent you don't control".
const NOT_YOURS: Filter = Filter::All(&[nonland(), Filter::Not(&yours())]);

pub static CARD: CardDef = Printed::UginsBinding
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, NOT_YOURS))
            .effect(&return_to_hand(target())),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[Filter::Colorless, mana_value_at_least(7)]),
        ))
        .in_graveyard()
        .effect(&sequence(&[
            may(you(), &exile(this())),
            reflexive(if_you_do(), 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&return_to_hand(permanents(NOT_YOURS))),
    ])
    .card();

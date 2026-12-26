// Generated from the card store by `just card header`: notes go below the end marker.
//! Leave {1}{W}
//! Instant
//!
//! Return any number of target permanents you own to your hand.
//!
//! Chance {3}{R}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Discard any number of cards, then draw that many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LeaveChance,
    PrintedShape::Leave,
    &[
        Printed::Leave.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::Owned(&Players::You),
            ))
            .effect(&return_to_hand(target()))]),
        Printed::Chance
            .abilities(&[Ability::spell().effect(&sequence(&[
                Effect::DiscardUpTo {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
                Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])])
            .casting(&[CastingOption::Aftermath]),
    ],
);

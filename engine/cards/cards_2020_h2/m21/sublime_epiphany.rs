// Generated from the card store by `just card header`: notes go below the end marker.
//! Sublime Epiphany {4}{U}{U}
//! Instant
//!
//! Choose one or more —
//! • Counter target spell.
//! • Counter target activated or triggered ability.
//! • Return target nonland permanent to its owner's hand.
//! • Create a token that's a copy of target creature you control.
//! • Target player draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SublimeEpiphany
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 5),
        &[
            Mode::new(&counter(target()), &[TargetSpec::spell()]),
            Mode::new(&counter(target()), &[TargetSpec::ability()]),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::permanent(Filter::Not(&land()))],
            ),
            Mode::new(
                &create_copy(you(), target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    creature_you_control(),
                )],
            ),
            Mode::new(
                &Effect::Draw {
                    player: target_player(),
                    count: Amount::Fixed(1),
                },
                &[TargetSpec::player()],
            ),
        ],
    ))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Reconstruct History {2}{R}{W}
//! Sorcery
//!
//! Return up to one target artifact card, up to one target enchantment card, up to one target
//! instant card, up to one target sorcery card, and up to one target planeswalker card from your
//! graveyard to your hand.
//! Exile Reconstruct History.
// End of the generated card header.
// Provisional (unread 98b9139410a4, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReconstructHistory
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                ]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(Objects::And(
                &target(),
                &Objects::And(
                    &nth_target(1),
                    &Objects::And(
                        &nth_target(2),
                        &Objects::And(&nth_target(3), &nth_target(4)),
                    ),
                ),
            )),
            exile(this()),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Blitz of the Thunder-Raptor {1}{R}
//! Instant
//!
//! Blitz of the Thunder-Raptor deals damage to target creature or planeswalker equal to the number
//! of instant and sorcery cards in your graveyard. If that creature or planeswalker would die this
//! turn, exile it instead.
// End of the generated card header.
// Provisional (unread 6a74e87ec1fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlitzOfTheThunderRaptor
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .card();

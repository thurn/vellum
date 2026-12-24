// Generated from the card store by `just card header`: notes go below the end marker.
//! Fertilid's Favor {3}{G}
//! Instant
//!
//! Target player searches their library for a basic land card, puts it onto the battlefield tapped,
//! then shuffles. Put two +1/+1 counters on up to one target artifact or creature.
// End of the generated card header.
// Provisional (unread 17321a7c3427, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FertilidsFavor
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ),
        ])
        .effect(&sequence(&[
            search(
                target_player(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            add_counters(nth_target(1), CounterKind::PlusOne, 2),
        ]))])
    .card();

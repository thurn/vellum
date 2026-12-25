// Generated from the card store by `just card header`: notes go below the end marker.
//! Clear the Stage {4}{B}
//! Instant
//!
//! Target creature gets -3/-3 until end of turn. If you control a creature with power 4 or greater,
//! you may return up to one target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread b37c148d37d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClearTheStage
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &may(you(), &return_to_hand(nth_target(1))),
            ),
        ]))])
    .card();

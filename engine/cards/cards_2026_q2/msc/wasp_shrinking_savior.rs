// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasp, Shrinking Savior {2}{U}
//! Legendary Creature — Human Hero, 1/3
//!
//! Flying
//! Whenever Wasp attacks, up to one other target creature gets -3/-0 until your next turn. Then
//! draw a card for each creature with power less than 0 on the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaspShrinkingSavior
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
        )
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::UntilYourNextTurn,
            ),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InZone(Zone::Battlefield),
                    Filter::stat(
                        Stat::Power,
                        Comparison::LessThan,
                        StatValue::Amount(&Amount::Fixed(0)),
                    ),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

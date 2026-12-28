// Generated from the card store by `just card header`: notes go below the end marker.
//! Nexus Mentality {3}{U}
//! Instant
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Move all counters from target nonland permanent you control onto another target nonland
//! permanent you control.
//! • Remove all counters from target nonland permanent you control. Draw a card for each counter
//! removed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND_YOU_CONTROL: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    yours(),
]));

pub static CARD: CardDef = Printed::NexusMentality
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &Effect::Keyword(&KeywordEffect::MoveAllCounters {
                    from: target(),
                    to: nth_target(1),
                }),
                &[NONLAND_YOU_CONTROL, NONLAND_YOU_CONTROL.distinct()],
            ),
            Mode::new(
                &sequence(&[
                    remove_all_counters(target()),
                    Effect::Draw {
                        player: you(),
                        count: Amount::ThatMany,
                    },
                ]),
                &[NONLAND_YOU_CONTROL],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();

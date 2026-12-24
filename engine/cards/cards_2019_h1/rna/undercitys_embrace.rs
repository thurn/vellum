// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity's Embrace {2}{B}
//! Instant
//!
//! Target opponent sacrifices a creature of their choice. If you control a creature with power 4 or
//! greater, you gain 4 life.
// End of the generated card header.
// Provisional (unread 0c885b543938, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercitysEmbrace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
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
                &gain_life(you(), 4),
            ),
        ]))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Icy Blast {X}{U}
//! Instant
//!
//! Tap X target creatures.
//! Ferocious — If you control a creature with power 4 or greater, those creatures don't untap
//! during their controllers' next untap steps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcyBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        creature(),
                        yours(),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &skip_next_untap(target()),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Ferocious")])
    .card();

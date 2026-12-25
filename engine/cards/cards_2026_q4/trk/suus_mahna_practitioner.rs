// Generated from the card store by `just card header`: notes go below the end marker.
//! Suus Mahna Practitioner {2}{U}
//! Creature — Vulcan Officer, 3/2
//!
//! Strange new worlds — {4}{U}, {T}: Tap target creature. This ability costs {X} less to activate,
//! where X is the number of differently named lands you control.
// End of the generated card header.
// Provisional (unread 6db51f11ae0a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuusMahnaPractitioner
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}{U}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

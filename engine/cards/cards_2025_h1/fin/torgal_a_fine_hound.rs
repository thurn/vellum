// Generated from the card store by `just card header`: notes go below the end marker.
//! Torgal, A Fine Hound {1}{G}
//! Legendary Creature — Wolf, 2/2
//!
//! Whenever you cast your first Human creature spell each turn, that creature enters with an
//! additional +1/+1 counter on it for each Dog and/or Wolf you control.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOGS_AND_WOLVES: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Dog),
        Filter::Subtype(Subtype::Wolf),
    ]),
    yours(),
]));

pub static CARD: CardDef = Printed::TorgalAFineHound
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(
                Players::You,
                Filter::All(&[creature(), Filter::Subtype(Subtype::Human)]),
            )
            .numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&enters_with_additional(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            Amount::Count(&DOGS_AND_WOLVES),
        )),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

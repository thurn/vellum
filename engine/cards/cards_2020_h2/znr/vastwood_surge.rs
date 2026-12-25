// Generated from the card store by `just card header`: notes go below the end marker.
//! Vastwood Surge {3}{G}
//! Sorcery
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Search your library for up to two basic land cards, put them onto the battlefield tapped, then
//! shuffle. If this spell was kicked, put two +1/+1 counters on each creature you control.
// End of the generated card header.
// Provisional (unread 70829cbfa9aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VastwoodSurge
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Search {
            player: Players::You,
            filter: Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        },
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                2,
            ),
        ),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Consult the Star Charts {1}{U}
//! Instant
//!
//! Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
//! Look at the top X cards of your library, where X is the number of lands you control. Put one of
//! those cards into your hand. If this spell was kicked, put two of those cards into your hand
//! instead. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ConsultTheStarCharts
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Count(&LANDS),
        take: Taken::PutIf {
            base: 1,
            condition: &Condition::Paid(CastingKind::Kicker),
            instead: 2,
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

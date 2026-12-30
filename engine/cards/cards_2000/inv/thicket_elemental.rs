// Generated from the card store by `just card header`: notes go below the end marker.
//! Thicket Elemental {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
//! When this creature enters, if it was kicked, you may reveal cards from the top of your library
//! until you reveal a creature card. If you do, put that card onto the battlefield and shuffle all
//! other cards revealed this way into your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThicketElemental
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&may(
            you(),
            &reveal_until_then(
                you(),
                creature(),
                &Revealed {
                    found: PutTo::Battlefield { tapped: false },
                    rest: LibraryRest::Shuffled,
                    matches: 1,
                },
            ),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

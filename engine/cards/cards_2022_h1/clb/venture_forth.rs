// Generated from the card store by `just card header`: notes go below the end marker.
//! Venture Forth {3}{G}
//! Sorcery
//!
//! Exile cards from the top of your library until you exile a land card. Put that card onto the
//! battlefield and the rest on the bottom of your library in a random order. Exile Venture Forth
//! with three time counters on it.
//! Suspend 3—{1}{G}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The rest": a land card that could not enter, such as Dryad Arbor under Containment Priest, stays
/// in exile.
const REST: Objects = Objects::Matching(&Objects::Those, nonland());

pub static CARD: CardDef = Printed::VentureForth
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            Effect::ExileUntil {
                player: Players::You,
                matching: ExileMatch::Card {
                    filter: land(),
                    below: None,
                },
                when_found: &put_onto_battlefield(&onto_battlefield_under(those(), you())),
            },
            put_into_library(REST, LibraryPosition::BottomRandom),
            exile(this()),
            add_counters(those(), CounterKind::Time, 3),
        ])),
        Ability::suspend(3, mana("{1}{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Second Sight {2}{U}
//! Instant
//!
//! Choose one —
//! • Look at the top five cards of target opponent's library, then put them back in any order.
//! • Look at the top five cards of your library, then put them back in any order.
//! Entwine {U} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecondSight
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Dig {
                player: you(),
                library: Some(&target_player()),
                look: Amount::Fixed(5),
                take: Taken::None,
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            },
            &[TargetSpec::opponent()],
        ),
        Mode::new(&reorder_top(you(), 5), &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{U}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Second Sight's caster reorders the targeted opponent's library")
                .hand(P0, &[Card::SecondSight])
                .battlefield(P0, &[Card::Island; 3])
                .library(P1, &[Card::Plains, Card::Swamp, Card::Forest])
                .actions(&[
                    ME.casts(Card::SecondSight),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    Resolve,
                    ME.picks(Card::Forest),
                    ME.picks(Card::Swamp),
                    // The Forest put on top is the card that opponent draws next.
                    THEM.has(Zone::Hand, Card::Forest, 1),
                    THEM.library_top(&[Card::Swamp, Card::Plains]),
                ]),
        ];
}

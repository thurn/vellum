// Generated from the card store by `just card header`: notes go below the end marker.
//! Maddening Cacophony {1}{U}
//! Sorcery
//!
//! Kicker {3}{U}
//! Each opponent mills eight cards. If this spell was kicked, instead each opponent mills half
//! their library, rounded up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MaddeningCacophony
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Kicker),
        &for_each_player(
            each_opponent(),
            &Effect::Mill {
                player: that_player(),
                count: Amount::Half {
                    of: &Amount::Count(&library_of(&Players::ThatPlayer)),
                    round_up: true,
                },
            },
        ),
        &mill(each_opponent(), 8),
    ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CACOPHONY: &str = Card::MaddeningCacophony;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Unkicked Maddening Cacophony mills eight")
            .battlefield(P0, &[Card::Island; 2])
            .hand(P0, &[CACOPHONY])
            .library(P1, &[Card::Forest; 9])
            .actions(&[
                ME.casts(CACOPHONY),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Forest, 8),
            ]),
        Scenario::new("Kicked Maddening Cacophony rounds an odd library up")
            .battlefield(P0, &[Card::Island; 6])
            .hand(P0, &[CACOPHONY])
            .library(P1, &[Card::Forest; 9])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: CACOPHONY,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                THEM.has(Zone::Graveyard, Card::Forest, 5),
            ]),
    ];
}

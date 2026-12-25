// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowan's Grim Search {2}{B}
//! Instant
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! If this spell was bargained, look at the top four cards of your library, then put up to two of
//! them back on top of your library in any order and the rest into your graveyard.
//! You draw two cards and you lose 2 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RowansGrimSearch
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::Paid(CastingKind::Bargain),
            &dig_up_to_top(
                you(),
                Amount::Fixed(4),
                Taken::None,
                2,
                LibraryRest::Graveyard,
            ),
        ),
        draw(you(), 2),
        lose_life(you(), 2),
    ]))])
    .casting(&[CastingOption::Bargain])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEARCH: &str = Card::RowansGrimSearch;
    const BOLT: &str = Card::LightningBolt;
    const BARGAINED: Action = Action::Cast {
        player: P0,
        card: SEARCH,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    const BOARD: &[&str] = &[Card::Swamp, Card::Swamp, Card::Swamp, Card::MishrasBauble];
    const LIBRARY: &[&str] = &[
        BOLT,
        Card::GiantGrowth,
        Card::Shock,
        Card::Island,
        Card::Forest,
        Card::Plains,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // "Up to two": one card goes back and is drawn first.
        Scenario::new("Bargained Rowan's Grim Search may put back only one card")
            .interaction(&[BOLT, Card::GiantGrowth, Card::Shock, Card::MishrasBauble])
            .battlefield(P0, BOARD)
            .hand(P0, &[SEARCH])
            .library(P0, LIBRARY)
            .actions(&[
                BARGAINED,
                Resolve,
                ME.yes(),
                ME.picks(BOLT),
                ME.no(),
                ME.has(Zone::Hand, BOLT, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Graveyard, Card::GiantGrowth, 1),
                ME.has(Zone::Graveyard, Card::Shock, 1),
                ME.has(Zone::Graveyard, Card::Island, 1),
                ME.life(18),
            ]),
        Scenario::new("Bargained Rowan's Grim Search may put back no card")
            .interaction(&[BOLT, Card::GiantGrowth, Card::Shock, Card::MishrasBauble])
            .battlefield(P0, BOARD)
            .hand(P0, &[SEARCH])
            .library(P0, LIBRARY)
            .actions(&[
                BARGAINED,
                Resolve,
                ME.no(),
                ME.has(Zone::Graveyard, BOLT, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.life(18),
            ]),
    ];
}

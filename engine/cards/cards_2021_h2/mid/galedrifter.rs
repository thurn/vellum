// Generated from the card store by `just card header`: notes go below the end marker.
//! Galedrifter {3}{U}
//! Creature — Hippogriff, 3/2
//!
//! Flying
//! Disturb {4}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Waildrifter
//! Creature — Hippogriff Spirit, 2/2
//!
//! Flying
//! If Waildrifter would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::Galedrifter,
    PrintedShape::Galedrifter,
    &[
        Printed::Galedrifter
            .keywords(Keywords::FLYING)
            .casting(&[CastingOption::Disturb(mana("{4}{U}"))]),
        Printed::Waildrifter
            .keywords(Keywords::FLYING)
            .abilities(&[exile_this_instead_of_graveyard()])
            .casting(&[CastingOption::Disturb(mana("{4}{U}"))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRIFTER: &str = Card::Galedrifter;

    /// Cast from the graveyard with disturb, the first option the face lists.
    const DISTURB: Action = Action::Cast {
        player: P0,
        card: DRIFTER,
        face: FaceIx::BACK,
        costs: Castings::only(0),
    };

    const SWAMPS_AND_ISLANDS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The first Waildrifter is a 1/1 Frog with no abilities, so Shrivel kills it alone. The
        // second one's ability is about itself, not every Waildrifter.
        Scenario::new("A Waildrifter without abilities dies beside another and is not exiled")
            .interaction(&[Card::TurnToFrog, Card::Shrivel])
            .battlefield(P0, SWAMPS_AND_ISLANDS)
            .graveyard(P0, &[DRIFTER, DRIFTER])
            .hand(P0, &[Card::TurnToFrog, Card::Shrivel])
            .actions(&[
                DISTURB,
                Resolve,
                ME.casts(Card::TurnToFrog),
                Resolve,
                DISTURB,
                Resolve,
                ME.casts(Card::Shrivel),
                Resolve,
                ME.controls(Card::Waildrifter, 1),
                ME.has(Zone::Graveyard, DRIFTER, 1),
                ME.has(Zone::Exile, DRIFTER, 0),
            ]),
        Scenario::new("A destroyed Waildrifter is exiled instead")
            .interaction(&[Card::Murder])
            .battlefield(P0, SWAMPS_AND_ISLANDS)
            .graveyard(P0, &[DRIFTER])
            .hand(P0, &[Card::Murder])
            .actions(&[
                DISTURB,
                Resolve,
                ME.casts(Card::Murder),
                Resolve,
                ME.controls(Card::Waildrifter, 0),
                ME.has(Zone::Graveyard, DRIFTER, 0),
                ME.has(Zone::Exile, DRIFTER, 1),
            ]),
    ];
}

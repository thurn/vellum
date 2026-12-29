// Generated from the card store by `just card header`: notes go below the end marker.
//! Vastlands Scavenger {1}{G}{G}
//! Creature — Bear Druid, 4/4
//!
//! Deathtouch
//! This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so
//! unprepares it.)
//!
//! Bind to Life {4}{G}
//! Instant
//!
//! Mill seven cards. Then put a creature card from among them onto the battlefield.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VastlandsScavengerBindToLife,
    PrintedShape::VastlandsScavenger,
    &[
        Printed::VastlandsScavenger
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[Ability::replacing(&Replacement::ENTERS_PREPARED)]),
        Printed::BindToLife
            .abilities(&[Ability::spell().effect(&sequence(&[
                mill(you(), 7),
                sequence(&[
                    choose(
                        you(),
                        Objects::Matching(&those(), creature()),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::StopThen])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::VastlandsScavengerBindToLife;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Bind to Life takes only a card it milled")
        .hand(P0, &[CARD_NAME])
        .battlefield(P0, &[Card::Forest; 8])
        .graveyard(P0, &[Prop::Vanilla])
        .library(P0, &[Card::Forest; 7])
        .actions(&[
            ME.casts("Vastlands Scavenger"),
            Resolve,
            ME.casts_face("Bind to Life", FaceIx::BACK),
            Resolve,
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ME.has(Zone::Graveyard, Card::Forest, 7),
            ME.controls(Prop::Vanilla, 0),
        ])];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Chrome Courier {1}{W}{U}
//! Artifact Creature — Thopter, 1/1
//!
//! Flying
//! When this creature enters, reveal the top two cards of your library. Put one of them into your
//! hand and the other into your graveyard. If you put an artifact card into your hand this way, you
//! gain 3 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAKE_ONE: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Hand { reveal: false },
    different: None,
};

static REVEAL_TWO: Effect = sequence(&[
    Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(2),
        take: Taken::ChooseRevealed(&TAKE_ONE),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    },
    if_then(
        Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
        &gain_life(you(), 3),
    ),
]);

pub static CARD: CardDef = Printed::ChromeCourier
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&REVEAL_TWO)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COURIER: &str = Card::ChromeCourier;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Chrome Courier gains no life for an artifact card put into the graveyard",
    )
    .hand(P0, &[COURIER])
    .battlefield(P0, &[Card::Plains, Card::Island, Card::Island])
    .library(P0, &[Prop::Artifact, Card::Forest])
    .actions(&[
        ME.casts(COURIER),
        Resolve,
        Resolve,
        ME.picks(Card::Forest),
        ME.has(Zone::Graveyard, Prop::Artifact, 1),
        ME.life(20),
    ])];
}

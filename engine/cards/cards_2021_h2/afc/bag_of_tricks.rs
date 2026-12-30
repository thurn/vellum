// Generated from the card store by `just card header`: notes go below the end marker.
//! Bag of Tricks {1}{G}
//! Artifact
//!
//! {4}{G}, {T}: Roll a d8. Reveal cards from the top of your library until you reveal a creature
//! card with mana value equal to the result. Put that card onto the battlefield and the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FOUND: Revealed = Revealed::new(
    PutTo::Battlefield { tapped: false },
    LibraryRest::Bottom(LibraryOrder::Random),
);

static TRICK: Effect = sequence(&[
    Effect::roll_d(8, &[]),
    reveal_until_then(
        you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::ThatMany),
            ),
        ]),
        &FOUND,
    ),
]);

pub static CARD: CardDef = Printed::BagOfTricks
    .abilities(&[Ability::activated(Cost::of(mana("{4}{G}"), &[CostPart::TAP])).effect(&TRICK)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAG: &str = Card::BagOfTricks;
    const BOARD: &[&str] = &[
        BAG,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Bag of Tricks reveals a library with no such creature and keeps it")
                .battlefield(P0, BOARD)
                .library(P0, &[Card::Island])
                .rolls(&[5])
                .actions(&[
                    ME.activates(BAG, 0),
                    Resolve,
                    ME.has(Zone::Library, Card::Island, 1),
                ]),
        ];
}

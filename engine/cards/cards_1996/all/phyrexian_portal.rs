// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Portal {3}
//! Artifact
//!
//! {3}: If your library has ten or more cards in it, target opponent looks at the top ten cards of
//! your library and separates them into two face-down piles. Exile one of those piles. Search the
//! other pile for a card, put it into your hand, then shuffle the rest of that pile into your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PORTAL: Effect = if_then(
    Condition::Compare(
        Amount::Count(&cards_in(Zone::Library, &Players::You, Filter::Any)),
        Comparison::AtLeast,
        Amount::Fixed(10),
    ),
    &Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(10),
        take: Taken::SearchOneOfTwoPiles {
            separator: &target_player(),
        },
        top: 0,
        top_optional: false,
        // Unused: the rest of the searched pile stays in the library.
        rest: LibraryRest::Graveyard,
    },
);

pub static CARD: CardDef = Printed::PhyrexianPortal
    .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
        .target(&TargetSpec::opponent())
        .effect(&PORTAL)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PORTAL: &str = Card::PhyrexianPortal;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Phyrexian Portal: exiles one pile and searches the other")
                .battlefield(P0, &[PORTAL, Card::Swamp, Card::Swamp, Card::Swamp])
                .library(
                    P0,
                    &[
                        Card::Island,
                        Card::Plains,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .actions(&[
                    ME.activates(PORTAL, 0),
                    Resolve,
                    THEM.picks_up_to(Card::Island),
                    THEM.done_picking(),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                    ME.picks(Card::Plains),
                    ME.has(Zone::Exile, Card::Island, 1),
                    ME.has(Zone::Hand, Card::Plains, 1),
                    ME.has_cards(Zone::Library, 8),
                ]),
        ];
}

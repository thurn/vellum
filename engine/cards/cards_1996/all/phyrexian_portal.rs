// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Portal {3}
//! Artifact
//!
//! {3}: If your library has ten or more cards in it, target opponent looks at the top ten cards of
//! your library and separates them into two face-down piles. Exile one of those piles. Search the
//! other pile for a card, put it into your hand, then shuffle the rest of that pile into your
//! library.
// End of the generated card header.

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

    pub const SCENARIOS: &[Scenario] = &[];
}

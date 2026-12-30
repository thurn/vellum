// Generated from the card store by `just card header`: notes go below the end marker.
//! Author of Shadows {4}{B}
//! Creature — Shade Warlock, 3/3
//!
//! When this creature enters, exile all opponents' graveyards. Choose a nonland card exiled this
//! way. You may cast that card for as long as it remains exiled, and you may spend mana as though
//! it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuthorOfShadows
    .abilities(&[when_enters(&sequence(&[
        exile(cards_in(Zone::Graveyard, &each_opponent(), Filter::Any)),
        choose(
            you(),
            matching(&Objects::ExiledThisWay, nonland()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        permit_cast(
            you(),
            those(),
            Duration::Indefinite,
            CastTerms::PLAIN.any_color(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUTHOR: &str = Card::AuthorOfShadows;
    const BEARS: &str = Prop::GreenCreature;
    const SWAMPS: [&str; 7] = [Card::Swamp; 7];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Author of Shadows exiles the graveyards and casts a card with any color",
            )
            .battlefield(P0, &SWAMPS)
            .hand(P0, &[AUTHOR])
            .graveyard(P1, &[BEARS, Card::Forest])
            .actions(&[
                ME.casts(AUTHOR),
                Resolve,
                Resolve,
                THEM.has_cards(Zone::Graveyard, 0),
                THEM.has_cards(Zone::Exile, 2),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.has_cards(Zone::Exile, 1),
            ]),
        ];
}

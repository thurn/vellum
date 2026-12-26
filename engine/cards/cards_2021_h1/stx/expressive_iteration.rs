// Generated from the card store by `just card header`: notes go below the end marker.
//! Expressive Iteration {U}{R}
//! Sorcery
//!
//! Look at the top three cards of your library. Put one of them into your hand, put one of them on
//! the bottom of your library, and exile one of them. You may play the exiled card this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TO_BOTTOM: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::LibraryBottom,
    different: None,
};

pub static CARD: CardDef = Printed::ExpressiveIteration
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig_looking(
            you(),
            Amount::Fixed(3),
            Taken::ChooseThen(&Choose::into_hand(1), &TO_BOTTOM),
            LibraryRest::Exile,
        ),
        permit_cast(
            you(),
            Objects::ExiledThisWay,
            Duration::EndOfTurn,
            CastTerms::PLAIN.played().worded_this_turn(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::ExpressiveIteration;

    const fn cast_with(name: &'static str, library: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Island, Card::Mountain])
            .library(P0, library)
    }

    pub const SCENARIOS: &[Scenario] = &[
        cast_with(
            "One card to the hand, one to the bottom and one to exile, to play this turn",
            &[Prop::Flier, Prop::Vanilla, Card::Plains, Card::Swamp],
        )
        .actions(&[
            ME.casts(SPELL),
            Resolve,
            ME.picks(Prop::Flier),
            ME.picks(Prop::Vanilla),
            ME.has(Zone::Hand, Prop::Flier, 1),
            ME.has(Zone::Exile, Card::Plains, 1),
            ME.library_top(&[Card::Swamp, Prop::Vanilla]),
            ME.plays(Card::Plains),
            ME.controls(Card::Plains, 1),
        ]),
        cast_with(
            "Of two cards the second goes to the bottom and none is exiled",
            &[Prop::Flier, Prop::Vanilla],
        )
        .actions(&[
            ME.casts(SPELL),
            Resolve,
            ME.picks(Prop::Flier),
            ME.has(Zone::Hand, Prop::Flier, 1),
            ME.has(Zone::Library, Prop::Vanilla, 1),
            ME.has_cards(Zone::Exile, 0),
        ]),
    ];
}

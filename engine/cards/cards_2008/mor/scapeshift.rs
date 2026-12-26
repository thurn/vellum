// Generated from the card store by `just card header`: notes go below the end marker.
//! Scapeshift {2}{G}{G}
//! Sorcery
//!
//! Sacrifice any number of lands. Search your library for up to that many land cards, put them onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scapeshift
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(
            you(),
            cards_in(Zone::Battlefield, &you(), Filter::Types(Types::LAND)),
            Prompt::new(Purpose::Sacrifice),
        ),
        sacrifice(those()),
        // A search for no cards doesn't shuffle, and this one must.
        if_else(
            Condition::Did,
            &Effect::Search {
                player: Players::You,
                filter: Filter::Types(Types::LAND),
                count: Amount::ThatMany,
                found: Found::OntoBattlefieldTapped,
            },
            &shuffle(you()),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIFT: &str = Card::Scapeshift;

    const fn shift(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
            )
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[SHIFT])
            .library(P0, &[Card::Mountain, Card::Swamp, Card::Plains])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Scapeshift shuffles though it sacrificed nothing")
            .interaction(&[Card::CosisTrickster])
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
            )
            .battlefield(P1, &[Card::CosisTrickster])
            .hand(P0, &[SHIFT])
            .library(P0, &[Card::Mountain, Card::Swamp])
            .actions(&[ME.casts(SHIFT), Resolve, ME.done_picking(), stack(1)]),
        shift("Scapeshift finds as many lands as it sacrificed").actions(&[
            ME.casts(SHIFT),
            Resolve,
            ME.picks_up_to(Card::Forest),
            ME.picks_up_to(Card::Forest),
            ME.done_picking(),
            ME.picks_up_to(Card::Mountain),
            ME.picks_up_to(Card::Swamp),
            ME.controls(Card::Mountain, 1),
            ME.controls(Card::Swamp, 1),
            ME.controls(Card::Forest, 2),
            THEM.controls(Card::Island, 1),
        ]),
        shift("Scapeshift may sacrifice nothing and then finds nothing").actions(&[
            ME.casts(SHIFT),
            Resolve,
            ME.done_picking(),
            ME.controls(Card::Forest, 4),
            ME.has_cards(Zone::Library, 3),
        ]),
    ];
}

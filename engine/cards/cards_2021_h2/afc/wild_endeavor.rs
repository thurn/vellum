// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Endeavor {4}{G}{G}
//! Sorcery
//!
//! Roll two d4 and choose one result. Create a number of 3/3 green Beast creature tokens equal to
//! that result. Then search your library for a number of basic land cards equal to the other
//! result, put them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wild Endeavor
static BEAST: CardDef = Token::BeastToken.card();

static BEASTS_THEN_LANDS: Effect = Effect::assign_pair(
    &create_tokens_arriving(you(), &BEAST, Amount::ThatMany, Arrival::NONE),
    &Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::ThatMany,
        found: Found::OntoBattlefieldTapped,
    },
);

pub static CARD: CardDef = Printed::WildEndeavor
    .abilities(&[
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: you(),
            count: Amount::Fixed(2),
            sides: 4,
            bonus: Amount::Fixed(0),
            highest_only: false,
            then: &[BEASTS_THEN_LANDS],
        }))),
    ])
    .card()
    .creating(&[&BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEASTS: &str = super::BEAST.name;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[Card::WildEndeavor])
        .battlefield(P0, &[Card::Forest; 6]);

    const CAST: Action = ME.casts(Card::WildEndeavor);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("the chosen result is Beasts and the other one tapped basic lands")
            .rolls(&[1, 3])
            .library(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Mountain, Card::Island],
            )
            .actions(&[
                CAST,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.picks_up_to(Card::Mountain),
                ME.controls(BEASTS, 3),
                ME.controls(Card::Mountain, 1),
                ME.tapped(Card::Mountain, 1),
            ]),
        SETUP
            .titled("a library with fewer basic lands than the result gives what it has")
            .rolls(&[1, 4])
            .library(P0, &[Card::Mountain])
            .actions(&[
                CAST,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.picks_up_to(Card::Mountain),
                ME.controls(BEASTS, 1),
                ME.controls(Card::Mountain, 1),
                ME.tapped(Card::Mountain, 1),
            ]),
    ];
}

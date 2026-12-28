// Generated from the card store by `just card header`: notes go below the end marker.
//! Plunge into Darkness {1}{B}
//! Instant
//!
//! Choose one —
//! • Sacrifice any number of creatures. You gain 3 life for each creature sacrificed this way.
//! • Pay any amount of life, then look at that many cards from the top of your library. Put one of
//! those cards into your hand and exile the rest.
//! Entwine {B} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Sacrifice any number of creatures. You gain 3 life for each creature sacrificed this way."
const FEED: Effect = sequence(&[
    choose_any_number(
        you(),
        permanents(creature_you_control()),
        Prompt::new(Purpose::Sacrifice),
    ),
    sacrifice(those()),
    Effect::GainLife {
        player: Players::You,
        amount: Amount::Times(3, &Amount::Count(&SACRIFICED)),
    },
]);
const SACRIFICED: Objects = sacrificed();

/// "Pay any amount of life, then look at that many cards from the top of your library. Put one
/// of those cards into your hand and exile the rest."
const SEARCH: Effect = sequence(&[
    may_pay_any_life(you()),
    dig_looking(
        you(),
        Amount::ThatMany,
        taken_into_hand(1),
        LibraryRest::Exile,
    ),
]);

pub static CARD: CardDef = Printed::PlungeIntoDarkness
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&FEED, &[]),
        Mode::new(&SEARCH, &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{B}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLUNGE: &str = Card::PlungeIntoDarkness;
    const BEAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Plunge into Darkness sacrifices the chosen creature for 3 life")
            .hand(P0, &[PLUNGE])
            .battlefield(P0, &[BEAR, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(PLUNGE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card: BEAR }),
                ME.has(Zone::Graveyard, BEAR, 1),
                ME.life(23),
            ]),
        Scenario::new("Entwined Plunge into Darkness paying no life looks at no cards")
            .hand(P0, &[PLUNGE])
            .library(P0, &[Card::Island, Card::Island])
            .battlefield(P0, &[BEAR, Card::Swamp, Card::Swamp, Card::Swamp])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: PLUNGE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.answers(DecisionKind::ChooseUpTo, Pick::Card { card: BEAR }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.life(23),
                ME.has_cards(Zone::Library, 2),
                ME.has_cards(Zone::Exile, 0),
            ]),
    ];
}

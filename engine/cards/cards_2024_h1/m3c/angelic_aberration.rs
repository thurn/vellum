// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Aberration {5}{W}
//! Creature — Eldrazi Angel, 4/4
//!
//! Devoid (This card has no color.)
//! Flying, vigilance
//! When this creature enters, sacrifice any number of creatures each with base power or toughness 1
//! or less. Create that many 4/4 colorless Eldrazi Angel creature tokens with flying and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::EldraziAngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

/// "Creatures each with base power or toughness 1 or less" that you control.
static FODDER: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::AnyOf(&[
        Filter::stat(Stat::BasePower, Comparison::AtMost, StatValue::Number(1)),
        Filter::stat(
            Stat::BaseToughness,
            Comparison::AtMost,
            StatValue::Number(1),
        ),
    ]),
]));

pub static CARD: CardDef = Printed::AngelicAberration
    .keywords(
        Keywords::DEVOID
            .union(Keywords::FLYING)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[when_enters(&sequence(&[
        choose_any_number(you(), FODDER, Prompt::new(Purpose::Sacrifice)),
        sacrifice(those()),
        create_tokens_arriving(you(), &ANGEL, Amount::ThatMany, Arrival::NONE),
    ]))])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ABERRATION: &str = Card::AngelicAberration;
    const PLAINS: &str = Card::Plains;
    const ELVES: &str = Card::LlanowarElves;
    const BEARS: &str = Card::GrizzlyBears;
    const ANGEL: &str = "Eldrazi Angel Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A 1/1 with a counter counts once, and a shrunken 2/2 is not offered")
            .seats(3)
            .battlefield(P0, &[PLAINS; 6])
            .permanents(
                P0,
                &[
                    Permanent::new(ELVES).counters(CounterKind::PlusOne, 1),
                    Permanent::new(BEARS).counters(CounterKind::MinusOne, 1),
                ],
            )
            .hand(P0, &[ABERRATION])
            .interaction(&[ELVES])
            .actions(&[
                ME.casts(ABERRATION),
                Resolve,
                Resolve,
                ME.picks_up_to(ELVES),
                ME.controls(BEARS, 1),
                ME.controls(ELVES, 0),
                ME.controls(ANGEL, 1),
            ]),
        Scenario::new("No creature need be sacrificed")
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ELVES])
            .hand(P0, &[ABERRATION])
            .interaction(&[ELVES])
            .actions(&[
                ME.casts(ABERRATION),
                Resolve,
                Resolve,
                ME.done_picking(),
                ME.controls(ELVES, 1),
                ME.controls(ANGEL, 0),
            ]),
    ];
}

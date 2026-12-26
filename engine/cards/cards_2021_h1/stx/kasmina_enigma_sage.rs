// Generated from the card store by `just card header`: notes go below the end marker.
//! Kasmina, Enigma Sage {1}{G}{U}
//! Legendary Planeswalker — Kasmina, loyalty 2
//!
//! Each other planeswalker you control has the loyalty abilities of Kasmina.
//! +2: Scry 1.
//! −X: Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it.
//! −8: Search your library for an instant or sorcery card that shares a color with this
//! planeswalker, exile that card, then shuffle. You may cast that card without paying its mana
//! cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Kasmina, Enigma Sage
static FRACTAL: CardDef = Token::FractalToken.card();

const YOUR_PLANESWALKERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    Filter::Whose(&Players::You),
]));

/// "An instant or sorcery card that shares a color with this planeswalker", which is the one whose
/// ability it is: Kasmina, or another that has it from her.
const SPELL_OF_ITS_COLOR: Filter = Filter::All(&[
    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    Filter::SharesColorWithThis,
]);

const SCRY: Ability = Ability::activated(Cost::loyalty(2)).effect(&scry(you(), 1));

static FRACTAL_WITH_COUNTERS: Effect = sequence(&[
    create_tokens(you(), &FRACTAL, 1),
    Effect::AddCounters {
        objects: those(),
        kind: CounterKind::PlusOne,
        count: Amount::X,
    },
]);

const MAKE_FRACTAL: Ability = Ability::activated(Cost::loyalty_x()).effect(&FRACTAL_WITH_COUNTERS);

const FIND_SPELL: Ability = Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
    search(you(), SPELL_OF_ITS_COLOR, Found::Exile),
    may_cast_free(you(), those()),
]));

pub static CARD: CardDef = Printed::KasminaEnigmaSage
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&YOUR_PLANESWALKERS),
            condition: None,
            modifications: &[
                Modification::grant(0),
                Modification::grant(1),
                Modification::grant(2),
            ],
        }),
        SCRY,
        MAKE_FRACTAL,
        FIND_SPELL,
    ])
    .grants(&[SCRY, MAKE_FRACTAL, FIND_SPELL])
    .card()
    .creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KASMINA: &str = Card::KasminaEnigmaSage;

    const fn at_loyalty(name: &'static str, permanents: &'static [Permanent]) -> Scenario {
        Scenario::new(name).permanents(P0, permanents)
    }

    pub const SCENARIOS: &[Scenario] = &[
        at_loyalty(
            "Kasmina finds a blue instant although her last ability took all of her loyalty",
            &[Permanent::new(KASMINA).counters(CounterKind::Loyalty, 8)],
        )
        .library(P0, &[Card::Island, Prop::Instant, Card::Island])
        .actions(&[
            ME.activates(KASMINA, 3),
            ME.controls(KASMINA, 0),
            Resolve,
            ME.picks_up_to(Prop::Instant),
            ME.has(Zone::Exile, Prop::Instant, 1),
        ]),
        at_loyalty(
            "Kasmina finds no white card",
            &[Permanent::new(KASMINA).counters(CounterKind::Loyalty, 9)],
        )
        .library(P0, &[Card::Island, Prop::Sorcery, Card::Island])
        .actions(&[
            ME.activates(KASMINA, 3),
            Resolve,
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 3),
        ]),
        at_loyalty(
            "A blue planeswalker with Kasmina's last ability finds no green card",
            &[
                Permanent::new(KASMINA).counters(CounterKind::Loyalty, 2),
                Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 9),
            ],
        )
        .interaction(&[Card::GiantGrowth])
        .library(P0, &[Card::Island, Card::GiantGrowth, Card::Island])
        .actions(&[
            ME.activates_granted(Prop::Planeswalker, 2),
            Resolve,
            ME.has_cards(Zone::Exile, 0),
            ME.has_loyalty(Prop::Planeswalker, 1),
            ME.has_loyalty(KASMINA, 2),
        ]),
    ];
}

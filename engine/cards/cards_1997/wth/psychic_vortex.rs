// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Vortex {2}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep—Draw a card. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of your end step, sacrifice a land and discard your hand.
// End of the generated card header.

use crate::prelude::*;

static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &draw(you(), 1),
    limit: UpkeepLimit::None,
}));

pub static CARD: CardDef = Printed::PsychicVortex
    .abilities(&[
        Ability::cumulative_upkeep_action(&UPKEEP),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VORTEX: &str = Card::PsychicVortex;
    const FAMILIAR: &str = Card::ObstinateFamiliar;
    const UPKEEP: Action = advance_to(3, TurnStep::Upkeep);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Psychic Vortex stays after Obstinate Familiar replaces both upkeep draws")
            .interaction(&[FAMILIAR])
            .at(2, P1, TurnStep::End)
            .permanents(
                P0,
                &[
                    Permanent::new(VORTEX).counters(CounterKind::Age, 1),
                    Permanent::new(FAMILIAR),
                ],
            )
            .library(P0, &[Card::Island])
            .actions(&[
                UPKEEP,
                Resolve,
                ME.yes(),
                ME.yes(),
                ME.yes(),
                // Take the normal draw so both oracles check the hand in the main phase.
                ME.no(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.counters(VORTEX, CounterKind::Age, 2),
                ME.controls(VORTEX, 1),
                ME.has_cards(Zone::Library, 0),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Paying for two age counters with one card left loses the game")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(VORTEX).counters(CounterKind::Age, 1)])
            .library(P0, &[Card::Island])
            .actions(&[UPKEEP, Resolve, ME.yes(), wins(THEM)]),
        Scenario::new(
            "Psychic Vortex draws for each age counter before costing a land and the whole hand",
        )
        .at(2, P1, TurnStep::End)
        .permanents(
            P0,
            &[
                Permanent::new(VORTEX).counters(CounterKind::Age, 1),
                Permanent::new(Card::Island),
            ],
        )
        .library(P0, &[Card::Forest; 4])
        .actions(&[
            UPKEEP,
            Resolve,
            ME.yes(),
            advance_to(3, TurnStep::End),
            ME.has_cards(Zone::Hand, 3),
            Resolve,
            ME.has(Zone::Graveyard, Card::Island, 1),
            ME.has(Zone::Graveyard, Card::Forest, 3),
            ME.has_cards(Zone::Hand, 0),
        ]),
    ];
}

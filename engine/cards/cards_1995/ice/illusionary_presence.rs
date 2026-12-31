// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionary Presence {1}{U}{U}
//! Creature — Illusion, 2/2
//!
//! Cumulative upkeep {U} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of your upkeep, choose a land type. This creature gains landwalk of the chosen
//! type until end of turn. (It can't be blocked as long as defending player controls a land of that
//! type.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionaryPresence
    .grants(&NONBASIC_LANDWALKS)
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{U}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose_value(you(), ChosenKind::LandType),
            modify(
                this(),
                &[Modification::Chosen {
                    kind: ChosenKind::LandType,
                    set: false,
                }],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRESENCE: &str = Card::IllusionaryPresence;
    const DESERT: &str = Card::Desert;

    pub const SCENARIOS: &[Scenario] = &[
        // Its controller puts the choice on the stack above the cumulative upkeep.
        Scenario::new("it has landwalk of a nonbasic type chosen in the upkeep")
            .interaction(&[DESERT])
            .battlefield(P0, &[PRESENCE, Card::Island])
            .battlefield(P1, &[DESERT, Prop::Flier])
            .at(2, P1, TurnStep::End)
            .actions(&[
                ME.answers(
                    DecisionKind::TriggerOrder,
                    Pick::Trigger {
                        card: PRESENCE,
                        ability: 0,
                    },
                ),
                Resolve,
                ME.chooses_named("Desert"),
                Resolve,
                ME.yes(),
                ME.counters(PRESENCE, CounterKind::Age, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PRESENCE),
                advance_to(3, TurnStep::EndOfCombat),
                THEM.life(18),
            ]),
    ];
}

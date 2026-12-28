// Generated from the card store by `just card header`: notes go below the end marker.
//! Command the Stage {2}{R}
//! Sorcery
//!
//! Create a 2/2 colorless Wizard Soldier creature token named Cadet, then put a +1/+1 counter on
//! each other Wizard token you control.
//! At the beginning of each upkeep, if an opponent was dealt noncombat damage last turn, return
//! this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Command the Stage
static CADET: CardDef = Token::Cadet.card();

const YOUR_WIZARD_TOKENS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Wizard),
    Filter::Token,
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::CommandTheStage
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &CADET, 1),
            add_counters(
                Objects::ExceptThose(&YOUR_WIZARD_TOKENS),
                CounterKind::PlusOne,
                1,
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::EachOpponent,
                    Tally::NoncombatDamageTaken,
                    Span::LastTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card()
    .creating(&[&CADET]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STAGE: &str = Card::CommandTheStage;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Command the Stage returns at the upkeep after a turn an opponent was burned",
        )
        .battlefield(P0, &[Card::Mountain])
        .hand(P0, &[Card::Shock])
        .graveyard(P0, &[STAGE])
        .interaction(&[Card::Shock])
        .actions(&[
            ME.casts(Card::Shock),
            ME.targets_player(THEM),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Hand, STAGE, 1),
        ]),
        Scenario::new("Command the Stage counters the older Cadet and not the new one")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[STAGE, STAGE])
            .actions(&[
                ME.casts(STAGE),
                Resolve,
                ME.casts(STAGE),
                Resolve,
                ME.controls("Cadet", 2),
                ME.token_pt("Cadet", 3, 3),
            ]),
    ];
}

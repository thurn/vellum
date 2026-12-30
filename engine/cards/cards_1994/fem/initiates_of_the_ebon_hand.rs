// Generated from the card store by `just card header`: notes go below the end marker.
//! Initiates of the Ebon Hand {B}
//! Creature — Cleric, 1/1
//!
//! {1}: Add {B}. If this ability has been activated four or more times this turn, sacrifice this
//! creature at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InitiatesOfTheEbonHand
    .abilities(&[
        Ability::mana_then(
            Cost::mana(mana("{1}")),
            &sequence(&[
                add_mana(you(), ManaSet::of(ManaColor::Black, 1)),
                if_then(
                    Condition::ActivatedAtLeastThisTurn(4),
                    &delay_with(1, this()),
                ),
            ]),
        ),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INITIATES: &str = Card::InitiatesOfTheEbonHand;
    const SPELL: &str = Prop::FlashCreature;

    const ACTIVATE: Action = ME.activates(INITIATES, 0);
    /// Each activation is in a step of its own, so that no {B} is left to pay the next with.
    const DRAW: Action = advance_to(2, TurnStep::Draw);
    const MAIN: Action = advance_to(2, TurnStep::PrecombatMain);
    const SECOND_MAIN: Action = advance_to(2, TurnStep::PostcombatMain);
    const NEXT_TURN: Action = advance_to(3, TurnStep::Upkeep);
    const FOUR_LANDS: &[&str] = &[
        INITIATES,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
    ];

    /// The other player's turn, so that no attack is asked about.
    const BASE: Scenario = Scenario::new("")
        .at(2, P1, TurnStep::Upkeep)
        .battlefield(P0, FOUR_LANDS);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Initiates activated three times stays")
            .actions(&[
                ACTIVATE,
                DRAW,
                ACTIVATE,
                MAIN,
                THEM.passes(),
                ACTIVATE,
                NEXT_TURN,
                ME.controls(INITIATES, 1),
            ]),
        BASE.titled("Initiates activated four times is sacrificed at the next end step")
            .actions(&[
                ACTIVATE,
                DRAW,
                ACTIVATE,
                MAIN,
                THEM.passes(),
                ACTIVATE,
                SECOND_MAIN,
                THEM.passes(),
                ACTIVATE,
                ME.controls(INITIATES, 1),
                NEXT_TURN,
                ME.controls(INITIATES, 0),
            ]),
        BASE.titled("A payment uses the Initiates that has not been activated three times")
            .hand(P0, &[SPELL])
            .battlefield(
                P0,
                &[
                    INITIATES,
                    INITIATES,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ACTIVATE,
                DRAW,
                ACTIVATE,
                MAIN,
                THEM.passes(),
                ACTIVATE,
                SECOND_MAIN,
                THEM.passes(),
                ME.casts(SPELL),
                ME.controls(SPELL, 1),
                NEXT_TURN,
                ME.controls(INITIATES, 2),
            ]),
        BASE.titled("A payment with a Swamp leaves the fourth activation alone")
            .hand(P0, &[SPELL])
            .battlefield(
                P0,
                &[
                    INITIATES,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ACTIVATE,
                DRAW,
                ACTIVATE,
                MAIN,
                THEM.passes(),
                ACTIVATE,
                SECOND_MAIN,
                THEM.passes(),
                ME.casts(SPELL),
                ME.controls(SPELL, 1),
                NEXT_TURN,
                ME.controls(INITIATES, 1),
            ]),
    ];
}

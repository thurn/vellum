// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul, the World Anew {12}
//! Legendary Creature — Eldrazi, 12/12
//!
//! When you cast this spell, gain control of all creatures target player controls.
//! Flying, protection from spells and from permanents that were cast this turn
//! When Emrakul leaves the battlefield, sacrifice all creatures you control.
//! Madness—Pay six {C}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Protection from spells and from permanents that were cast this turn."
static PROTECTION: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[
        Modification::AddProtection(Protection::From(&Filter::InZone(Zone::Stack))),
        Modification::AddProtection(Protection::PermanentsCastThisTurn),
    ],
};

pub static CARD: CardDef = Printed::EmrakulTheWorldAnew
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Madness(mana("{C}{C}{C}{C}{C}{C}"))])
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::player())
            .effect(&modify(
                permanents_controlled_by(&target_player(), creature()),
                &[Modification::Control],
                Duration::Indefinite,
            )),
        Ability::static_ability(&PROTECTION),
        Ability::triggered(&Trigger::LEAVES).effect(&sacrifice(permanents(creature_you_control()))),
        Ability::madness(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A discarded Emrakul cast for madness takes the opponent's creatures")
                .interaction(&[Card::OneWithNothing, Card::Memnite, Card::DiabolicEdict])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Wastes,
                        Card::Wastes,
                        Card::Wastes,
                        Card::Wastes,
                        Card::Wastes,
                        Card::Wastes,
                    ],
                )
                .hand(P0, &[Card::EmrakulTheWorldAnew, Card::OneWithNothing])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[Card::Swamp, Card::Swamp, Card::Memnite, Card::Memnite],
                )
                .hand(P1, &[Card::DiabolicEdict])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::OneWithNothing),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 2,
                    }),
                    Action::pass(P0),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::cast(P1, Card::DiabolicEdict),
                    Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::EmrakulTheWorldAnew),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::Memnite),
                        count: 2,
                    }),
                ]),
        ];
}

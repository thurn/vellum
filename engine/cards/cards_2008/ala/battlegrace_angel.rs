// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlegrace Angel {3}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Whenever a creature you control attacks alone, it gains lifelink until end of turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::BattlegraceAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::exalted(),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A lone attacker gets +1/+1 and lifelink from Battlegrace Angel")
                .at(1, P0, TurnStep::BeginningOfCombat)
                .battlefield(P0, &[Card::BattlegraceAngel, Card::GrizzlyBears])
                .actions(&[
                    ME.attacks_with(Card::GrizzlyBears),
                    ME.done_attacking(),
                    ME.answers(
                        DecisionKind::TriggerOrder,
                        Pick::Trigger {
                            card: Card::BattlegraceAngel,
                            ability: 0,
                        },
                    ),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.life(23),
                    THEM.life(17),
                ]),
        ];
}

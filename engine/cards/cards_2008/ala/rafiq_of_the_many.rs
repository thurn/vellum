// Generated from the card store by `just card header`: notes go below the end marker.
//! Rafiq of the Many {1}{G}{W}{U}
//! Legendary Creature — Human Knight, 3/3
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! Whenever a creature you control attacks alone, it gains double strike until end of turn.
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

pub static CARD: CardDef = Printed::RafiqOfTheMany
    .abilities(&[
        Ability::exalted(),
        Ability::triggered(&TRIGGER_0).effect(&modify(
            that_card(),
            &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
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
            Scenario::new("A lone attacker gets +1/+1 and double strike from Rafiq of the Many")
                .at(1, P0, TurnStep::BeginningOfCombat)
                .battlefield(P0, &[Card::RafiqOfTheMany, Card::GrizzlyBears])
                .actions(&[
                    ME.attacks_with(Card::GrizzlyBears),
                    ME.done_attacking(),
                    ME.answers(
                        DecisionKind::TriggerOrder,
                        Pick::Trigger {
                            card: Card::RafiqOfTheMany,
                            ability: 0,
                        },
                    ),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(14),
                ]),
        ];
}

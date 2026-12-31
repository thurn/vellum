// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Puppeteers {6}{U}
//! Creature — Faerie Wizard, 4/4
//!
//! Flying, ward {2}
//! When this creature enters, create two 1/1 black Faerie Rogue creature tokens with flying.
//! Whenever a creature you control with flying attacks, you may have it become a red Dragon with
//! base power and toughness 4/4 in addition to its other colors and types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Shadow Puppeteers
static FAERIE_ROGUE: CardDef = Token::FaerieRogueToken.keywords(Keywords::FLYING).card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::ShadowPuppeteers
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        when_enters(&create_tokens(you(), &FAERIE_ROGUE, 2)),
        Ability::triggered(&TRIGGER_1).effect(&may(
            you(),
            &modify(
                that_card(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddColors(Colors::RED),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Dragon),
                ],
                Duration::EndOfTurn,
            ),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&FAERIE_ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Shadow Puppeteers' 4/4 Dragon still gets Glen Elendra Liege's bonus")
                .interaction(&[Card::GlenElendraLiege])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::GlenElendraLiege,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[Card::ShadowPuppeteers])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::ShadowPuppeteers),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::choose(P0, DecisionKind::Attacker, "Faerie Rogue Token"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::AdvanceTo {
                        turn: 3,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 15,
                    }),
                ]),
        ];
}

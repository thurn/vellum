// Generated from the card store by `just card header`: notes go below the end marker.
//! Ovika, Enigma Goliath {5}{U}{R}
//! Legendary Creature — Phyrexian Nightmare, 6/6
//!
//! Flying
//! Ward—{3}, Pay 3 life.
//! Whenever you cast a noncreature spell, create X 1/1 red Phyrexian Goblin creature tokens, where
//! X is the mana value of that spell. They gain haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ovika, Enigma Goliath
static PHYREXIAN_GOBLIN: CardDef = Token::PhyrexianGoblinToken.card();

pub static CARD: CardDef = Printed::OvikaEnigmaGoliath
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::of(mana("{3}"), &[CostPart::Life(3)])),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .where_x()
            .effect(&sequence(&[
                create_tokens_arriving(
                    you(),
                    &PHYREXIAN_GOBLIN,
                    Amount::ManaValue(Objects::TriggeredOn),
                    Arrival::NONE,
                ),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OVIKA: &str = Card::OvikaEnigmaGoliath;

    pub const SCENARIOS: &[Scenario] = &[
        // Ward with a mana part and a life part takes both.
        Scenario::new("Paying 3 mana and 3 life to Ovika's ward lets the removal resolve")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[OVIKA])
            .battlefield(P1, &[Card::Island; 6])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                THEM.casts(Prop::Removal),
                stack(2),
                Resolve,
                THEM.yes(),
                THEM.life(17),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, OVIKA, 1),
            ]),
    ];
}

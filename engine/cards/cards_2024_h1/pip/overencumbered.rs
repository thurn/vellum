// Generated from the card store by `just card header`: notes go below the end marker.
//! Overencumbered {1}{W}
//! Enchantment — Aura
//!
//! Enchant opponent
//! When this Aura enters, enchanted opponent creates a Clue token, a Food token, and a Junk token.
//! At the beginning of combat on enchanted opponent's turn, that player may pay {1} for each
//! artifact they control. If they don't, creatures can't attack this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, FOOD, JUNK};

/// "Each artifact they control".
const THEIR_ARTIFACTS: Amount = Amount::Count(&permanents_controlled_by(
    &Players::ThatPlayer,
    Filter::Types(Types::ARTIFACT),
));

pub static CARD: CardDef = Printed::Overencumbered
    .abilities(&[
        Ability::spell().target(&TargetSpec::opponent()),
        when_enters(&create_tokens_together(
            Players::Enchanted,
            &[(&CLUE, 1), (&FOOD, 1), (&JUNK, 1)],
        )),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::Enchanted,
        ))
        .effect(&sequence(&[
            may_pay_cost(
                Players::ThatPlayer,
                Cost::part(&CostPart::GenericFor(&THEIR_ARTIFACTS)),
            ),
            if_then(
                Condition::Not(&Condition::Did),
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Attack(permanents(Filter::Types(Types::CREATURE))),
                        when: When::Never,
                    },
                    Duration::EndOfCombat,
                ),
            ),
        ])),
    ])
    .card()
    .creating(&[&CLUE, &FOOD, &JUNK]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    use crate::tokens::{CLUE_TOKEN, FOOD_TOKEN, JUNK_TOKEN};

    const AURA: &str = Card::Overencumbered;
    const BEARS: &str = Prop::GreenCreature;

    const fn enchanted(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[AURA])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .battlefield(P1, &[BEARS, Card::Forest, Card::Forest, Card::Forest])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        enchanted("the enchanted opponent gets three tokens and may pay {1} for each artifact")
            .actions(&[
                ME.casts(AURA),
                THEM.passes(),
                THEM.controls(CLUE_TOKEN, 1),
                THEM.controls(FOOD_TOKEN, 1),
                THEM.controls(JUNK_TOKEN, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.yes(),
                THEM.attacks_with(BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
        enchanted("refusing Overencumbered's payment keeps creatures from attacking that combat")
            .actions(&[
                ME.casts(AURA),
                THEM.passes(),
                advance_to(2, TurnStep::BeginningOfCombat),
                Resolve,
                THEM.no(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
    ];
}

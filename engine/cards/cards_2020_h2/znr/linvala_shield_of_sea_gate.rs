// Generated from the card store by `just card header`: notes go below the end marker.
//! Linvala, Shield of Sea Gate {1}{W}{U}
//! Legendary Creature — Angel Wizard, 3/3
//!
//! Flying
//! At the beginning of combat on your turn, if you have a full party, choose target nonland
//! permanent an opponent controls. Until your next turn, it can't attack or block, and its
//! activated abilities can't be activated.
//! Sacrifice Linvala: Choose hexproof or indestructible. Creatures you control gain that ability
//! until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FULL_PARTY: Condition = Condition::Compare(
    Amount::Party(Players::You),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

static CHOICE: [Modification; 2] = [
    Modification::AddKeywords(Keywords::HEXPROOF),
    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
];

pub static CARD: CardDef = Printed::LinvalaShieldOfSeaGate
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&FULL_PARTY)
            .target(&TargetSpec::permanent(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::AttackOrBlock(target()),
                        when: When::Never,
                    },
                    Duration::UntilYourNextTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::EachPlayer,
                        what: Governed::ActivateAbilitiesOf(target()),
                        when: When::Never,
                    },
                    Duration::UntilYourNextTurn,
                ),
            ])),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify_by_choice(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &CHOICE,
            Duration::EndOfTurn,
        )),
    ])
    .card();

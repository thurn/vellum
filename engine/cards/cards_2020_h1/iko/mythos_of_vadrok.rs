// Generated from the card store by `just card header`: notes go below the end marker.
//! Mythos of Vadrok {2}{R}{R}
//! Sorcery
//!
//! Mythos of Vadrok deals 5 damage divided as you choose among any number of target creatures
//! and/or planeswalkers. If {W}{U} was spent to cast this spell, until your next turn, those
//! permanents can't attack or block and their activated abilities can't be activated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythosOfVadrok
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            ))
            .range(0, 5),
        )
        .effect(&sequence(&[
            deal_divided(5),
            if_then(
                Condition::SpentMana(mana("{W}{U}")),
                &sequence(&[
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
                ]),
            ),
        ]))])
    .card();

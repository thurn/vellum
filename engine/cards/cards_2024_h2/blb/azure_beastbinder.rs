// Generated from the card store by `just card header`: notes go below the end marker.
//! Azure Beastbinder {1}{U}
//! Creature — Rat Rogue, 1/3
//!
//! Vigilance
//! This creature can't be blocked by creatures with power 2 or greater.
//! Whenever this creature attacks, up to one target artifact, creature, or planeswalker an opponent
//! controls loses all abilities until your next turn. If it's a creature, it also has base power
//! and toughness 2/2 until your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TARGETS: Filter = Filter::All(&[
    Filter::Types(
        Types::ARTIFACT
            .union(Types::CREATURE)
            .union(Types::PLANESWALKER),
    ),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::AzureBeastbinder
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_least(2)),
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, TARGETS))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::LoseAllAbilities],
                    Duration::UntilYourNextTurn,
                ),
                if_then(
                    Condition::Is(target(), creature()),
                    &modify(
                        target(),
                        &[Modification::SetBasePt(
                            &Amount::Fixed(2),
                            &Amount::Fixed(2),
                        )],
                        Duration::UntilYourNextTurn,
                    ),
                ),
            ])),
    ])
    .card();

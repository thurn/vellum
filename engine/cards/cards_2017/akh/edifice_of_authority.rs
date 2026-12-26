// Generated from the card store by `just card header`: notes go below the end marker.
//! Edifice of Authority {3}
//! Artifact
//!
//! {1}, {T}: Target creature can't attack this turn. Put a brick counter on this artifact.
//! {1}, {T}: Until your next turn, target creature can't attack or block and its activated
//! abilities can't be activated. Activate only if there are three or more brick counters on this
//! artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::EdificeOfAuthority
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Attack(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
                add_counters(this(), CounterKind::Brick, 1),
            ])),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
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
            ]))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Brick),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
    ])
    .card();

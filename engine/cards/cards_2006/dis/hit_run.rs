// Generated from the card store by `just card header`: notes go below the end marker.
//! Hit {1}{B}{R}
//! Instant
//!
//! Target player sacrifices an artifact or creature of their choice. Hit deals damage to that
//! player equal to that permanent's mana value.
//!
//! Run {3}{R}{G}
//! Instant
//!
//! Attacking creatures you control get +1/+0 until end of turn for each other attacking creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ATTACKING: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]);

/// Each affected creature is attacking, so it has one fewer "other" attackers than there are.
const OTHER_ATTACKERS: Amount =
    Amount::Difference(&Amount::Count(&permanents(ATTACKING)), &Amount::Fixed(1));

pub static CARD: CardDef = card_with_shape(
    Card::HitRun,
    PrintedShape::Hit,
    &[
        Printed::Hit.abilities(&[Ability::spell().target(&TargetSpec::player()).effect(
            &sequence(&[
                sacrifice_chosen(
                    target_player(),
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    1,
                ),
                Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: Amount::ManaValue(those()),
                },
            ]),
        )]),
        Printed::Run.abilities(&[Ability::spell().effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Whose(&Players::You),
            ])),
            &[Modification::plus_pt_by(
                &OTHER_ATTACKERS,
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Run gives each of two attackers +1/+0, not +2/+0")
                .hand(P0, &[Card::HitRun])
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Mountain,
                        Card::Mountain,
                        Prop::Vanilla,
                        Prop::Flier,
                    ],
                )
                .actions(&[
                    ME.passes(),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.attacks_with(Prop::Flier),
                    ME.casts_face(Card::HitRun, FaceIx::BACK),
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(13),
                ]),
        ];
}

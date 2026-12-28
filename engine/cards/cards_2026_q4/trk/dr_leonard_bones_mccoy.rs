// Generated from the card store by `just card header`: notes go below the end marker.
//! Dr. Leonard "Bones" McCoy {1}{G}{G}
//! Legendary Creature — Human Doctor, 3/2
//!
//! Flash
//! When Dr. McCoy enters, choose one —
//! • Return target non-Doctor permanent card from your graveyard to your hand.
//! • Choose up to one other target creature. When it dies this turn, return that card to the
//! battlefield under its owner's control with a +1/+1 counter on it at the beginning of the next
//! end step.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrLeonardBonesMccoy
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Subtype(Subtype::Doctor)),
                        Filter::Whose(&Players::You),
                    ]),
                )],
            ),
            Mode::new(
                &delay_with(1, target()),
                &[
                    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                        .other(),
                ],
            ),
        ])),
        Ability::triggered(&Trigger::carried_dies_this_turn())
            .effect(&delay_with(2, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                ..onto_battlefield(carried_object())
            }),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::DrLeonardBonesMccoy;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("the chosen creature dies and returns with a counter at the next end step")
        .battlefield(P0, &[BEARS, Card::Forest, Card::Forest, Card::Forest])
        .battlefield(P1, &[Prop::GreenCreature])
        .hand(P0, &[SELF])
        .actions(&[
            ME.casts(SELF),
            Resolve,
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(BEARS, 0),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(BEARS, CounterKind::PlusOne, 1),
        ])];
}

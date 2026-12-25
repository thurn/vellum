// Generated from the card store by `just card header`: notes go below the end marker.
//! Tranquil Frillback {2}{G}
//! Creature — Dinosaur, 3/3
//!
//! When this creature enters, you may pay {G} up to three times. When you pay this cost one or more
//! times, choose up to that many —
//! • Destroy target artifact or enchantment.
//! • Exile target player's graveyard.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Carried, 3),
    &[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::ENCHANTMENT),
            ))],
        ),
        Mode::new(
            &exile(graveyard_of(&target_player())),
            &[TargetSpec::player()],
        ),
        Mode::new(&gain_life(you(), 4), &[]),
    ],
);

pub static CARD: CardDef = Printed::TranquilFrillback
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            may_pay_up_to(you(), mana("{G}"), 3),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).choosing(&MODES),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Tranquil Frillback pays once and chooses to gain 4 life")
                .battlefield(P0, &[Card::Forest; 4])
                .hand(P0, &[Card::TranquilFrillback])
                .actions(&[
                    ME.casts(Card::TranquilFrillback),
                    Resolve,
                    Resolve,
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                    Resolve,
                    ME.life(24),
                ]),
        ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Balor {3}{R}{R}
//! Creature — Demon, 5/5
//!
//! Flying
//! Whenever this creature attacks or dies, choose one or more. Each mode must target a different
//! player.
//! • Target opponent draws three cards, then discards three cards at random.
//! • Target opponent sacrifices a nontoken artifact of their choice.
//! • This creature deals damage to target opponent equal to the number of cards in their hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::range(1, 3),
    &[
        Mode::new(
            &sequence(&[
                draw(target_player(), 3),
                discard_at_random(target_player(), Amount::Fixed(3)),
            ]),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &sacrifice_chosen(
                target_player(),
                Filter::All(&[nontoken(), Filter::Types(Types::ARTIFACT)]),
                1,
            ),
            &[TargetSpec::opponent()],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&hand_of(&target_player())),
            },
            &[TargetSpec::opponent()],
        ),
    ],
)
.distinct_targets();

pub static CARD: CardDef = Printed::Balor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS.also(&Trigger::DIES)).choosing(&MODES)])
    .card();

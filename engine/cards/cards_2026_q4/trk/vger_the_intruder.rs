// Generated from the card store by `just card header`: notes go below the end marker.
//! V'Ger, the Intruder {6}{U}
//! Legendary Artifact Creature — Construct, 5/7
//!
//! Flying
//! Whenever V'Ger enters or attacks, choose one —
//! • Look at target opponent's hand, then draw a card.
//! • Creatures your opponents control get -1/-0 until your next turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);
static CHOICES: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[look_at(you(), hand_of(&target_player())), draw(you(), 1)]),
        &[TargetSpec::opponent()],
    ),
    Mode::new(
        &modify(
            permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-1, 0)],
            Duration::UntilYourNextTurn,
        ),
        &[],
    ),
]);
pub static CARD: CardDef = Printed::VgerTheIntruder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS).choosing(&CHOICES)])
    .card();

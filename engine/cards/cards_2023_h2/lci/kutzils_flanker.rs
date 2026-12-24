// Generated from the card store by `just card header`: notes go below the end marker.
//! Kutzil's Flanker {2}{W}
//! Creature — Cat Warrior, 3/1
//!
//! Flash
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature for each creature that left the battlefield under your
//! control this turn.
//! • You gain 2 life and scry 2.
//! • Exile target player's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &Effect::AddCounters {
            objects: Objects::This,
            kind: CounterKind::PlusOne,
            count: Amount::Tally(Players::You, Tally::CreaturesLeft, Span::ThisTurn),
        },
        &[],
    ),
    Mode::new(&sequence(&[gain_life(you(), 2), scry(you(), 2)]), &[]),
    Mode::new(
        &exile(graveyard_of(&target_player())),
        &[TargetSpec::player()],
    ),
]);

pub static CARD: CardDef = Printed::KutzilsFlanker
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();

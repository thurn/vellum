// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Pilfered Proof {1}{W}
//! Enchantment — Case
//!
//! Whenever a Detective you control enters or is turned face up, put a +1/+1 counter on it.
//! To solve — You control three or more Detectives. (If unsolved, solve at the beginning of your
//! end step.)
//! Solved — If one or more tokens would be created under your control, those tokens plus a Clue
//! token are created instead. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;
use vellum_card::Subject;

const YOUR_DETECTIVE: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Detective), yours()]);

const TURNED_UP: Trigger = Trigger::of(TriggerEvent::TurnedFaceUp, Subject::A(YOUR_DETECTIVE));

const ENTERS_OR_TURNED_UP: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::A(YOUR_DETECTIVE)).also(&TURNED_UP);

const YOUR_DETECTIVES: Objects = permanents(YOUR_DETECTIVE);

const THREE_DETECTIVES: Condition = Condition::Compare(
    Amount::Count(&YOUR_DETECTIVES),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::CaseOfThePilferedProof
    .abilities(&[
        Ability::triggered(&ENTERS_OR_TURNED_UP).effect(&add_counters(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            1,
        )),
        Ability::to_solve(&THREE_DETECTIVES),
        Ability::replacing(&Replacement::plus_token(Players::You, &CLUE)).solved(),
    ])
    .card()
    .creating(&[&CLUE]);

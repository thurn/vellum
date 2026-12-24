// Generated from the card store by `just card header`: notes go below the end marker.
//! Evidence Examiner {G}{U}
//! Creature — Merfolk Detective, 2/2
//!
//! At the beginning of combat on your turn, you may collect evidence 4. (Exile cards with total
//! mana value 4 or greater from your graveyard.)
//! Whenever you collect evidence, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

pub static CARD: CardDef = Printed::EvidenceExaminer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&may_pay_cost(you(), Cost::collect_evidence(4))),
        Ability::triggered(&Trigger::COLLECTS_EVIDENCE).effect(&investigate()),
    ])
    .card()
    .creating(&[&CLUE]);

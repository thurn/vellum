// Generated from the card store by `just card header`: notes go below the end marker.
//! Frantic Scapegoat {R}
//! Creature — Goat, 1/1
//!
//! Haste
//! When this creature enters, suspect it. (It has menace and can't block.)
//! Whenever one or more other creatures you control enter, if this creature is suspected, you may
//! suspect one of the other creatures. If you do, this creature is no longer suspected.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const OTHER_CREATURES_ENTER: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[creature(), yours()])),
)
.batched();

static PASS_THE_BLAME: Effect = sequence(&[
    may_choose(
        you(),
        Objects::Carried,
        Prompt::new(Purpose::Choose).most(1),
    ),
    Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
        those(),
    ))),
    if_then(
        if_you_do(),
        &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Unsuspect(
            this(),
        ))),
    ),
]);

pub static CARD: CardDef = Printed::FranticScapegoat
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(this()),
        ))),
        Ability::triggered(&OTHER_CREATURES_ENTER)
            .only_if(&Condition::Is(this(), Filter::Suspected))
            .effect(&PASS_THE_BLAME),
    ])
    .card();

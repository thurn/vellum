// Generated from the card store by `just card header`: notes go below the end marker.
//! Doc Samson, Super Psychiatrist {4}{G}
//! Legendary Creature — Gamma Doctor Hero, 3/6
//!
//! If you would put one or more counters on a permanent you control, put that many plus one of each
//! of those kinds of counters on that permanent instead.
//! {T}: Add X mana of any one color, where X is Doc Samson's power.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DocSamsonSuperPsychiatrist
    .abilities(&[
        Ability::replacing(&Replacement::any_counters_you_put_on(
            &Filter::Whose(&Players::You),
            Rewrite::Plus(1),
        )),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Power(Objects::This))],
        )
        .where_x(),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();

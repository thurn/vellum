// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Whispered Hopes {2}{G}
//! Creature — Spirit, 1/1
//!
//! If one or more +1/+1 counters would be put on a permanent you control, that many plus one +1/+1
//! counters are put on that permanent instead.
//! {T}: Add X mana of any one color, where X is this creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfWhisperedHopes
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &Filter::Whose(&Players::You),
            Some(CounterKind::PlusOne),
            false,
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


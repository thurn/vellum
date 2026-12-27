// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Surge {8}{G}{G}
//! Sorcery
//!
//! Exile the top card of your library. If it's a permanent card, you may put it onto the
//! battlefield. If you do, repeat this process.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SURGE: Effect = sequence(&[
    exile(top_of_library(&Players::You, 1)),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
]);

pub static CARD: CardDef = Printed::PrimalSurge
    .abilities(&[Ability::spell().effect(&repeat_while(you(), &SURGE, &Condition::Did))])
    .card();

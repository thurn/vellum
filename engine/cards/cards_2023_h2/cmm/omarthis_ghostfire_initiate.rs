// Generated from the card store by `just card header`: notes go below the end marker.
//! Omarthis, Ghostfire Initiate {X}{X}
//! Legendary Creature — Spirit Snake, 0/0
//!
//! Omarthis enters with X +1/+1 counters on it.
//! Whenever you put one or more +1/+1 counters on another colorless creature, you may put a +1/+1
//! counter on Omarthis.
//! When Omarthis dies, manifest a number of cards from the top of your library equal to the number
//! of counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERS_PUT: Trigger = Trigger::counters_put(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colorless,
    ])),
)
.batched()
.whose(Players::You);

pub static CARD: CardDef = Printed::OmarthisGhostfireInitiate
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&COUNTERS_PUT)
            .effect(&may(you(), &add_counters(this(), CounterKind::PlusOne, 1))),
        Ability::triggered(&Trigger::DIES).effect(&Effect::Manifest(vellum_card::Manifest {
            player: you(),
            cards: top_of_library_amount(&you(), &Amount::AllCounters(&Objects::This)),
            way: vellum_card::FaceDownWay::Manifest,
        })),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

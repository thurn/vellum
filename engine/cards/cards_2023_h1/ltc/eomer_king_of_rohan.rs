// Generated from the card store by `just card header`: notes go below the end marker.
//! Éomer, King of Rohan {3}{R}{W}
//! Legendary Creature — Human Noble, 2/2
//!
//! Double strike
//! Éomer enters with a +1/+1 counter on it for each other Human you control.
//! When Éomer enters, target player becomes the monarch. Éomer deals damage equal to its power to
//! any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const OTHER_HUMANS: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Human),
    yours(),
])));

pub static CARD: CardDef = Printed::EomerKingOfRohan
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Count(&OTHER_HUMANS),
        )),
        when_enters(&sequence(&[
            become_monarch(target_player()),
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(1)),
                amount: Amount::Power(Objects::This),
            },
        ]))
        .targeting(&[TargetSpec::player(), TargetSpec::any_target()]),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

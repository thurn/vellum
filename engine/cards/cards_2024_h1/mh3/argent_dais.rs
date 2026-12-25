// Generated from the card store by `just card header`: notes go below the end marker.
//! Argent Dais {1}{W}
//! Artifact
//!
//! This artifact enters with two oil counters on it.
//! Whenever two or more creatures attack, put an oil counter on this artifact.
//! {2}, {T}, Remove two oil counters from this artifact: Exile another target nonland permanent.
//! Its controller draws two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_ATTACK: Trigger =
    Trigger::attack_with(Players::EachPlayer, creature(), Declared::at_least(2));

pub static CARD: CardDef = Printed::ArgentDais
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        Ability::triggered(&TWO_ATTACK).effect(&add_counters(this(), CounterKind::Oil, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove_n(CounterKind::Oil, 2)],
        ))
        .target(&TargetSpec::one(TargetKind::Permanent, nonland()).other())
        .effect(&sequence(&[
            exile(target()),
            draw(controller_of(target()), 2),
        ])),
    ])
    .card();

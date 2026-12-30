// Generated from the card store by `just card header`: notes go below the end marker.
//! Superior Numbers {G}{G}
//! Sorcery
//!
//! Superior Numbers deals damage to target creature equal to the number of creatures you control in
//! excess of the number of creatures target opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOURS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));
static THEIRS: Amount = Amount::Count(&permanents_controlled_by(
    &nth_target_player(1),
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = Printed::SuperiorNumbers
    .abilities(&[Ability::spell()
        .recipient_first()
        .targeting(&[TargetSpec::creature(), TargetSpec::opponent()])
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Difference(&YOURS, &THEIRS),
        })])
    .card();

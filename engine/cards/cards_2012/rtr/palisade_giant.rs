// Generated from the card store by `just card header`: notes go below the end marker.
//! Palisade Giant {4}{W}{W}
//! Creature — Giant Soldier, 2/7
//!
//! All damage that would be dealt to you and other permanents you control is dealt to this creature
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All damage that would be dealt to you and other permanents you control".
static YOURS: DamageMatch = DamageMatch {
    to: Some(Recipients::Both(
        Players::You,
        Objects::Other(&permanents(Filter::Whose(&Players::You))),
    )),
    ..DamageMatch::ANY
};

pub static CARD: CardDef = Printed::PalisadeGiant
    .abilities(
        &[Ability::replacing(&Replacement::redirects_damage_matching(
            &YOURS,
            Objects::This,
        ))],
    )
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Detention Sphere {1}{W}{U}
//! Enchantment
//!
//! When this enchantment enters, you may exile target nonland permanent not named Detention Sphere
//! and all other permanents with the same name as that permanent.
//! When this enchantment leaves the battlefield, return the exiled cards to the battlefield under
//! their owner's control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SAME_NAME: Filter = Filter::SameNameAs(&target());

pub static CARD: CardDef = Printed::DetentionSphere
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Not(&Filter::Named(Card::DetentionSphere)),
            ])))
            .effect(&may(
                you(),
                &exile_linked(Objects::And(&target(), &permanents(SAME_NAME))),
            )),
        when_leaves(&return_to_battlefield(exiled_with_this())),
    ])
    .card();

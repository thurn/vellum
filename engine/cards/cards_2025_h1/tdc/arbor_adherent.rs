// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbor Adherent {3}{G}
//! Creature — Dog Druid, 2/4
//!
//! {T}: Add one mana of any color.
//! {T}: Add X mana of any one color, where X is the greatest toughness among other creatures you
//! control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArborAdherent
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Greatest(
                Stat::Toughness,
                &Objects::Other(&permanents(creature_you_control())),
            ))],
        ),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Furystoke Giant {3}{R}{R}
//! Creature — Giant Warrior, 3/3
//!
//! When this creature enters, other creatures you control gain "{T}: This creature deals 2 damage
//! to any target" until end of turn.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FurystokeGiant
    .abilities(&[
        when_enters(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        )),
        Ability::persist(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();

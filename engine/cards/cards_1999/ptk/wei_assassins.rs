// Generated from the card store by `just card header`: notes go below the end marker.
//! Wei Assassins {3}{B}{B}
//! Creature — Human Soldier Assassin, 3/2
//!
//! When this creature enters, target opponent chooses a creature they control. Destroy that
//! creature.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeiAssassins
    .abilities(&[when_enters(&sequence(&[
        choose_cards_among(
            target_player(),
            permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
            1,
        ),
        destroy(those()),
    ]))
    .target(&TargetSpec::opponent())])
    .card();

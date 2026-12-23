// Generated from the card store by `just card header`: notes go below the end marker.
//! Water Tribe Rallier {1}{W}
//! Creature — Human Soldier Ally, 2/2
//!
//! Waterbend {5}: Look at the top four cards of your library. You may reveal a creature card with
//! power 3 or less from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order. (While paying a waterbend cost, you can tap your artifacts and
//! creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const SMALL_CREATURE: Filter = Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(3)]);

pub static CARD: CardDef = Printed::WaterTribeRallier
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::generic(5), &[CostPart::waterbend(5)])).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(SMALL_CREATURE)),
            LibraryOrder::Random,
        )),
    ])
    .card();

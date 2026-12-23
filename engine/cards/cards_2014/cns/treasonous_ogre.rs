// Generated from the card store by `just card header`: notes go below the end marker.
//! Treasonous Ogre {3}{R}
//! Creature — Ogre Shaman, 2/3
//!
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
//! Pay 3 life: Add {R}.
// End of the generated card header.
// Phase draft 701cf5d567f5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreasonousOgre
    .abilities(&[
        Ability::DETHRONE,
        Ability::mana(
            Cost::of_parts(&[CostPart::Life(3)]),
            ManaSet::one(ManaColor::Red),
        ),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Village Ruffians {2}{B/G}
//! Creature — Human Soldier Rogue, 3/1
//!
//! When this creature dies, earthbend 2. (Target land you control becomes a 0/0 creature with haste
//! that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the
//! battlefield tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthVillageRuffians
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&earthbend_target())
        .effect(&earthbend(target(), Amount::Fixed(2)))])
    .card();

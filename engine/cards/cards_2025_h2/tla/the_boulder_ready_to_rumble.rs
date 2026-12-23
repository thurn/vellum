// Generated from the card store by `just card header`: notes go below the end marker.
//! The Boulder, Ready to Rumble {3}{G}
//! Legendary Creature — Human Warrior Performer, 4/4
//!
//! Whenever The Boulder attacks, earthbend X, where X is the number of creatures you control with
//! power 4 or greater. (Target land you control becomes a 0/0 creature with haste that's still a
//! land. Put X +1/+1 counters on it. When it dies or is exiled, return it to the battlefield
//! tapped.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBoulderReadyToRumble
    .abilities(&[whenever_attacks(&earthbend(
        target(),
        Amount::Count(&permanents(Filter::All(&[
            creature(),
            yours(),
            power_at_least(4),
        ]))),
    ))
    .target(&earthbend_target())])
    .card();

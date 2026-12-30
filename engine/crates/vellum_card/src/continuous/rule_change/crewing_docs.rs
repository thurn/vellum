//! The full rules of the variants of [`Governed`] that say with how much power a
//! creature stations, saddles or crews, one section for each variant. The module holds no code: the
//! variants' doc comments link here so that the enum stays short.
//!
//! # `StationsWith`
//!
//! These station as [`Assigns::Toughness`] says.
//!
//! These creatures station permanents using their toughness rather than their power, as
//! [`Assigns::Toughness`](super::Assigns::Toughness) says ([CR 702.184c]): "Static abilities may
//! modify the result of a station ability by causing it to use a characteristic other than the
//! tapped creature's power to determine the number of counters placed on the permanent with the
//! station ability." Read for the creature a station cost tapped as the ability resolves, from last
//! known information if it has left. It does not change which creatures may be tapped. Made with
//! [`When::AsUsual`], for "you", of the creatures a filter accepts. Tapestry Warden.
//!
//! # `StationsWithPowerTimes`
//!
//! This creature stations Spacecraft as though its power were `factor` times as great.
//!
//! The creature with the ability stations Spacecraft as though its power were `factor` times as
//! great: "Sulu stations Spacecraft and crews Vehicles as though his power were tripled."
//! ([CR 609.4]): "This applies only to the stated effect." A permanent with station that is no
//! Spacecraft, such as a Planet, gets its real power, which the other rules keep reading too. The number is found as the ability resolves, and the creature is read as it last existed
//! if it has left (see CR 608.2h). A creature that stations with its toughness
//! ([`Governed::StationsWith`]) uses that, and its power counts for nothing. Several multiply. Made
//! with [`When::AsUsual`], for "you", of the creature itself
//! ([`Objects::This`](crate::Objects::This)). Sulu, Heroic Helmsman.
//!
//! [CR 702.184c]: https://yawgatog.com/resources/magic-rules/#R702184c
//!
//! # `CrewsWith`
//!
//! These saddle and crew as [`CrewPower`] says.
//!
//! These creatures saddle Mounts and crew Vehicles with an amount other than their power, as
//! [`CrewPower`] says: "This creature saddles Mounts and crews Vehicles as though its power
//! were 2 greater." With [`CrewPower::PlusToCrew`] they only crew so. The other rules keep reading the creature's real power ([CR 609.4]):
//! "Some effects state that a player may do something 'as though' some condition were true or
//! a creature can do something 'as though' some condition were true. This applies only to the
//! stated effect." It counts toward the total that a crew or a saddle cost asks for
//! ([CR 702.122a], [CR 702.171a]) and doesn't change which creatures may be tapped. Made with
//! [`When::AsUsual`], for "you", of the creature with the ability ([`Objects::This`]).
//!
//! [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
//! [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
//! [CR 702.171a]: https://yawgatog.com/resources/magic-rules/#R702171a

// The names that the sections link to.
#[cfg(doc)]
use super::Assigns;
#[cfg(doc)]
use super::{CrewPower, Governed, When};
#[cfg(doc)]
use crate::effect::Objects;

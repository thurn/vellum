// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of the Viper {G}
//! Instant
//!
//! Put a +1/+1 counter, a reach counter, and a deathtouch counter on target creature. Untap it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfTheViper
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::Stop])
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            add_counters(target(), CounterKind::Reach, 1),
            add_counters(target(), CounterKind::Deathtouch, 1),
            Effect::Untap(target()),
        ]))])
    .card();

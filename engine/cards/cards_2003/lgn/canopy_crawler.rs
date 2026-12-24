// Generated from the card store by `just card header`: notes go below the end marker.
//! Canopy Crawler {3}{G}
//! Creature — Beast, 2/2
//!
//! Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Beast card you reveal in
//! your hand.)
//! {T}: Target creature gets +1/+1 until end of turn for each +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 480cad72f683, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanopyCrawler
    .abilities(&[
        Ability::amplify(1),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Counters(Objects::This, CounterKind::PlusOne),
                    &Amount::Counters(Objects::This, CounterKind::PlusOne),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();

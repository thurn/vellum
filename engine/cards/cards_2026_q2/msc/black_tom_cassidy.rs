// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Tom Cassidy {1}{G}
//! Legendary Creature — Mutant Villain, 1/3
//!
//! {T}: Add {G}. If you control another Mutant, you gain 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackTomCassidy
    .abilities(&[Ability::mana_then(
        Cost::TAP,
        &sequence(&[
            add_mana(you(), ManaSet::one(ManaColor::Green)),
            if_then(
                Condition::Compare(
                    Amount::Count(&Objects::Other(&Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::All(&[
                            Filter::Subtype(Subtype::Mutant),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]),
                    })),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &gain_life(you(), 1),
            ),
        ]),
    )])
    .card();

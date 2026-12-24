// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyserpent Seeker {G}{U}
//! Creature — Snake, 1/1
//!
//! Flying, deathtouch
//! Exhaust — {4}: Reveal cards from the top of your library until you reveal two land cards. Put
//! those land cards onto the battlefield tapped and the rest on the bottom of your library in a
//! random order. Put a +1/+1 counter on this creature. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyserpentSeeker
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::activated(Cost::of(mana("{4}"), &[]))
        .effect(&sequence(&[
            reveal_until_then(
                you(),
                land(),
                &Revealed::new(
                    PutTo::Battlefield { tapped: true },
                    LibraryRest::Bottom(LibraryOrder::Random),
                )
                .matching(2),
            ),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))
        .exhaust()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

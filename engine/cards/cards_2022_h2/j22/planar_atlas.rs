// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Atlas {2}
//! Artifact
//!
//! This artifact enters tapped.
//! When this artifact enters, you may look at the top four cards of your library. If you do, reveal
//! up to one land card from among them, then put that card on top of your library and the rest on
//! the bottom in a random order.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarAtlas
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::May {
            player: Players::You,
            effect: &Effect::Dig {
                player: Players::You,
                library: None,
                look: Amount::Fixed(4),
                take: Taken::Choose(&Choose {
                    count: 1,
                    up_to: true,
                    filter: land(),
                    to: PutTo::RevealOnTop,
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Random),
            },
        }),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

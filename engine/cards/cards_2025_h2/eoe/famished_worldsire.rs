// Generated from the card store by `just card header`: notes go below the end marker.
//! Famished Worldsire {5}{G}{G}{G}
//! Creature — Leviathan, 0/0
//!
//! Ward {3}
//! Devour land 3 (As this creature enters, you may sacrifice any number of lands. It enters with
//! three times that many +1/+1 counters on it.)
//! When this creature enters, look at the top X cards of your library, where X is this creature's
//! power. Put any number of land cards from among them onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DEVOUR_LAND: Replacement = Replacement::devour(3, &land());

static LANDS_ONTO_THE_BATTLEFIELD: Choose = Choose {
    count: u8::MAX,
    up_to: true,
    filter: land(),
    to: PutTo::Battlefield { tapped: true },
    different: None,
};

pub static CARD: CardDef = Printed::FamishedWorldsire
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::devour_filtered(&DEVOUR_LAND),
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Power(this()),
            take: Taken::Choose(&LANDS_ONTO_THE_BATTLEFIELD),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Shuffled,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

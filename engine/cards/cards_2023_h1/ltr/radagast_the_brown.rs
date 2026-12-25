// Generated from the card store by `just card header`: notes go below the end marker.
//! Radagast the Brown {2}{G}{G}
//! Legendary Creature — Avatar Wizard, 2/5
//!
//! Whenever Radagast or another nontoken creature you control enters, look at the top X cards of
//! your library, where X is that creature's mana value. You may reveal a creature card that doesn't
//! share a creature type with a creature you control from among those cards and put it into your
//! hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const YOUR_CREATURE: Filter = Filter::All(&[creature(), yours()]);

/// "Radagast or another nontoken creature you control enters". A token copy of Radagast
/// triggers its own ability.
static ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Token),
    ])),
);

pub static CARD: CardDef = Printed::RadagastTheBrown
    .abilities(&[Ability::triggered(&ENTERS).effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::ManaValue(Objects::TriggeredOn),
        take: Taken::Choose(&may_reveal_into_hand(Filter::All(&[
            creature(),
            Filter::Not(&Filter::SharesCreatureTypeWith(&YOUR_CREATURE)),
        ]))),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

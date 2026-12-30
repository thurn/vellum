// Generated from the card store by `just card header`: notes go below the end marker.
//! For the Ancestors {2}{G}
//! Instant
//!
//! Choose a creature type. Look at the top six cards of your library. You may reveal any number of
//! cards of the chosen type from among them and put the revealed cards into your hand. Put the rest
//! on the bottom of your library in a random order.
//! Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForTheAncestors
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        dig_choose(
            you(),
            6,
            &Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::Chosen(ChosenKind::CreatureType),
                to: PutTo::Hand { reveal: true },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And, Join::Stop])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Lieutenant Nyota Uhura {2}{U}
//! Legendary Creature — Human Officer, 2/3
//!
//! Strange new worlds — {4}, {T}: Target opponent exiles the top X cards of their library, where X
//! is the number of differently named lands you control. You may cast an instant or sorcery spell
//! from among them without paying its mana cost. Then that player puts the rest on the bottom of
//! their library in a random order.
// End of the generated card header.

use crate::prelude::*;

const LAND_NAMES: Amount =
    Amount::Distinct(Quality::Name, &permanents(Filter::All(&[land(), yours()])));
const INSTANT_OR_SORCERY: Filter = Filter::Types(Types::INSTANT.union(Types::SORCERY));

pub static CARD: CardDef = Printed::LieutenantNyotaUhura
    .abilities(&[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            exile(top_of_library_amount(&target_player(), &LAND_NAMES)),
            may_cast_on(
                you(),
                Objects::Matching(&those(), INSTANT_OR_SORCERY),
                &CastTerms::FREE,
            ),
            put_into_library(those(), LibraryPosition::BottomRandom),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

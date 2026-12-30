// Generated from the card store by `just card header`: notes go below the end marker.
//! Summons of Saruman {X}{U}{R}
//! Sorcery
//!
//! Amass Orcs X. Mill X cards. You may cast an instant or sorcery spell with mana value X or less
//! from among them without paying its mana cost. (To amass Orcs X, put X +1/+1 counters on an Army
//! you control. It's also an Orc. If you don't control an Army, create a 0/0 black Orc Army
//! creature token first.)
//! Flashback—{3}{U}{R}, Exile X cards from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MILLED_SPELLS: Objects = matching(
    &Objects::Milled,
    Filter::All(&[
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        mana_value_at_most_x(),
    ]),
);

pub static CARD: CardDef = Printed::SummonsOfSaruman
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}{R}"),
        parts: &[CostPart::exile_x_from_graveyard(Filter::Any)],
    }])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Amass {
            player: you(),
            army: crate::tokens::ORCS,
            count: Amount::X,
        },
        Effect::Mill {
            player: you(),
            count: Amount::X,
        },
        may_cast_on(you(), MILLED_SPELLS, &CastTerms::FREE),
    ]))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

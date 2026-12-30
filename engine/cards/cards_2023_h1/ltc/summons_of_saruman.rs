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

use crate::prelude::*;

const MILLED_SPELLS: Objects = matching(
    &Objects::Milled,
    Filter::AnyOf(&[
        Filter::Types(Types::INSTANT),
        Filter::Types(Types::SORCERY),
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
        Effect::MayCast {
            player: Players::You,
            card: MILLED_SPELLS,
            terms: &CastTerms::FREE,
            // "Mana value X or less" is less than X plus 1.
            free_below: Some(Amount::Plus(1, &Amount::X)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: false,
            instead: None,
        },
    ]))])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

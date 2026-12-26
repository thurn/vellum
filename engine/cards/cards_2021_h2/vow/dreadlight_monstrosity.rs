// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadlight Monstrosity {4}{U}{U}
//! Creature — Crab Horror, 5/5
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! {3}{U}{U}: This creature can't be blocked this turn. Activate only if you own a card in exile.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OWNS_A_CARD_IN_EXILE: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Exile,
        filter: Filter::Owned(&Players::You),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::DreadlightMonstrosity
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::activated(Cost::mana(mana("{3}{U}{U}")))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ))
            .only_if(&OWNS_A_CARD_IN_EXILE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

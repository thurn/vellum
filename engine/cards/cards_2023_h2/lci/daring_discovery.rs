// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Discovery {4}{R}
//! Sorcery
//!
//! Up to three target creatures can't block this turn.
//! Discover 4. (Exile cards from the top of your library until you exile a nonland card with mana
//! value 4 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on
//! the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(4));

pub static CARD: CardDef = Printed::DaringDiscovery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            DISCOVER,
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

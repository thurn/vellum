// Generated from the card store by `just card header`: notes go below the end marker.
//! Island Sanctuary {1}{W}
//! Enchantment
//!
//! If you would draw a card during your draw step, instead you may skip that draw. If you do, until
//! your next turn, you can't be attacked except by creatures with flying and/or islandwalk.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You can't be attacked except by creatures with flying and/or islandwalk".
static SHELTERED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackYou(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            Filter::Not(&Filter::Keywords(Keywords::ISLANDWALK)),
        ]),
    }),
    when: When::Never,
};

pub static CARD: CardDef = Printed::IslandSanctuary
    .abilities(&[
        Ability::replacing(&Replacement::may_replace_draws(Players::You))
            .only_if(&during(Some(Players::You), TurnPoint::Step(TurnStep::Draw)))
            .effect(&change_rule(&SHELTERED, Duration::UntilYourNextTurn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

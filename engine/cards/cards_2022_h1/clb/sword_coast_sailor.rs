// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword Coast Sailor {1}{U}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever this creature attacks a player, if no opponent has
//! more life than that player, this creature can't be blocked this turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SwordCoastSailor
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::EachOpponent))
            .only_if(&Condition::DefenderAtMaxOpponentLife)
            .effect(&change_rule(&UNBLOCKABLE, Duration::EndOfTurn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

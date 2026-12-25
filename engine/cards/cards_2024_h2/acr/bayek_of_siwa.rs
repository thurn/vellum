// Generated from the card store by `just card header`: notes go below the end marker.
//! Bayek of Siwa {3}{R}{W}
//! Legendary Creature — Human Assassin, 3/4
//!
//! Double strike
//! During your turn, other historic creatures you control have double strike.
//! Disguise {1}{R}{W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}.
//! Turn it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BayekOfSiwa
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            creature(),
            Filter::Historic,
            yours(),
        ]))),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{R}{W}")))])
    .card();

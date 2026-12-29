// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Explorer {2}{G}
//! Creature — Insect Scout, 2/4
//!
//! Lands you control enter untapped.
//! Whenever you attack a player, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::LANDER;

const YOU_ATTACK_A_PLAYER: Trigger =
    Trigger::attack_with(Players::You, Filter::Any, Declared::ANY.at_player());

pub static CARD: CardDef = Printed::HorizonExplorer
    .abilities(&[
        Ability::replacing(&Replacement::enter_untapped(&Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&YOU_ATTACK_A_PLAYER).effect(&create_tokens(you(), &LANDER, 1)),
    ])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

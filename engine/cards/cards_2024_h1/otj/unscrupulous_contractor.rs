// Generated from the card store by `just card header`: notes go below the end marker.
//! Unscrupulous Contractor {2}{B}
//! Creature — Human Assassin, 3/2
//!
//! When this creature enters, you may sacrifice a creature. When you do, target player draws two
//! cards and loses 2 life.
//! Plot {2}{B} (You may pay {2}{B} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnscrupulousContractor
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            reflexive(Condition::Did, 1),
        ]))
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And]),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 2),
                lose_life(target_player(), 2),
            ]))
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::And]),
        Ability::plot(mana("{2}{B}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

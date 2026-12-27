// Generated from the card store by `just card header`: notes go below the end marker.
//! Frenetic Sliver {1}{U}{R}
//! Creature — Sliver, 2/2
//!
//! All Slivers have "{0}: If this permanent is on the battlefield, flip a coin. If you win the
//! flip, exile this permanent and return it to the battlefield under its owner's control at the
//! beginning of the next end step. If you lose the flip, sacrifice it."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FreneticSliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Sliver)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .grants(&[
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&if_then(
            Condition::OnBattlefield(this()),
            &sequence(&[
                flip_coin(you()),
                if_else(
                    if_you_win_the_flip(),
                    &sequence(&[exile(this()), delay_with(1, those())]),
                    &sacrifice(this()),
                ),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

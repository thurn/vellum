// Generated from the card store by `just card header`: notes go below the end marker.
//! Cornered by Black Mages {1}{B}{B}
//! Sorcery
//!
//! Target opponent sacrifices a creature of their choice.
//! Create a 0/1 black Wizard creature token with "Whenever you cast a noncreature spell, this token
//! deals 1 damage to each opponent."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cornered by Black Mages
static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(
            &Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();

pub static CARD: CardDef = Printed::CorneredByBlackMages
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            create_tokens(you(), &WIZARD, 1),
        ]))])
    .card()
    .creating(&[&WIZARD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

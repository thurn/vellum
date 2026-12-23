// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Power {3}{B}
//! Sorcery
//!
//! You draw two cards and you lose 2 life. Create a 0/1 black Wizard creature token with "Whenever
//! you cast a noncreature spell, this token deals 1 damage to each opponent."
//! Wizards you control get +1/+0 and gain lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Circle of Power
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

pub static CARD: CardDef = Printed::CircleOfPower
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        lose_life(you(), 2),
        create_tokens(you(), &WIZARD, 1),
        modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Wizard),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&WIZARD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Rin and Seri, Inseparable {1}{R}{G}{W}
//! Legendary Creature — Dog Cat, 4/4
//!
//! Whenever you cast a Dog spell, create a 1/1 green Cat creature token.
//! Whenever you cast a Cat spell, create a 1/1 white Dog creature token.
//! {R}{G}{W}, {T}: Rin and Seri deals damage to any target equal to the number of Dogs you control.
//! You gain life equal to the number of Cats you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rin and Seri, Inseparable
use vellum_card::SpecIx;
static CAT: CardDef = Token::CatTokenG11.card();
static DOG: CardDef = Token::DogToken.card();

pub static CARD: CardDef = Printed::RinAndSeriInseparable
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Subtype(Subtype::Dog)))
            .effect(&create_tokens(you(), &CAT, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Subtype(Subtype::Cat)))
            .effect(&create_tokens(you(), &DOG, 1)),
        Ability::activated(Cost::of(mana("{R}{G}{W}"), &[CostPart::TAP]))
            .recipient_first()
            .target(&TargetSpec::any_target())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Dog),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Cat),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Stop])])
    .card()
    .creating(&[&CAT, &DOG]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

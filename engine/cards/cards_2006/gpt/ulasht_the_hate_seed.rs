// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulasht, the Hate Seed {2}{R}{G}
//! Legendary Creature — Hellion Hydra, 0/0
//!
//! Ulasht enters with a +1/+1 counter on it for each other red creature you control and a +1/+1
//! counter on it for each other green creature you control.
//! {1}, Remove a +1/+1 counter from Ulasht: Choose one —
//! • Ulasht deals 1 damage to target creature.
//! • Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ulasht, the Hate Seed
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::UlashtTheHateSeed
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Sum(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::RED),
                    Filter::Whose(&Players::You),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                    Filter::Whose(&Players::You),
                ])))),
            ),
        )),
        Ability::activated_modal(
            Cost::of(mana("{1}"), &[CostPart::remove(CounterKind::PlusOne)]),
            &Modal::choose_one(&[
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(1),
                    },
                    &[TargetSpec::creature()],
                ),
                Mode::new(&create_tokens(you(), &SAPROLING, 1), &[]),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Bow of Nylea {1}{G}{G}
//! Legendary Enchantment Artifact
//!
//! Attacking creatures you control have deathtouch.
//! {1}{G}, {T}: Choose one —
//! • Put a +1/+1 counter on target creature.
//! • Bow of Nylea deals 2 damage to target creature with flying.
//! • You gain 3 life.
//! • Put up to four target cards from your graveyard on the bottom of your library in any order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BowOfNylea
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::activated_modal(
            Cost::of(mana("{1}{G}"), &[CostPart::TAP]),
            &Modal::choose_one(&[
                Mode::new(
                    &add_counters(target(), CounterKind::PlusOne, 1),
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(2),
                    },
                    &[TargetSpec::permanent(Filter::All(&[
                        creature(),
                        Filter::Keywords(Keywords::FLYING),
                    ]))],
                ),
                Mode::new(&gain_life(you(), 3), &[]),
                Mode::new(
                    &put_into_library(target(), LibraryPosition::BottomAnyOrder),
                    &[TargetSpec::up_to(
                        4,
                        TargetKind::GraveyardCard,
                        Filter::Whose(&Players::You),
                    )],
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

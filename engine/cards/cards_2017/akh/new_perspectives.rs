// Generated from the card store by `just card header`: notes go below the end marker.
//! New Perspectives {5}{U}
//! Enchantment
//!
//! When this enchantment enters, draw three cards.
//! As long as you have seven or more cards in hand, you may pay {0} rather than pay cycling costs.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARDS_IN_HAND: Objects = cards_in(Zone::Hand, &Players::You, Filter::Any);

pub static CARD: CardDef = Printed::NewPerspectives
    .abilities(&[
        when_enters(&draw(you(), 3)),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::FreeCycling,
                targeting: None,
            },
        ))
        .only_if(&Condition::Compare(
            Amount::Count(&CARDS_IN_HAND),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PERSPECTIVES: &str = Card::NewPerspectives;
    const WRAITH: &str = Card::StreetWraith;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Seven cards in hand let a player cycle for nothing")
                .interaction(&[WRAITH])
                .battlefield(P0, &[PERSPECTIVES])
                .hand(
                    P0,
                    &[
                        WRAITH,
                        WRAITH,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    ME.activates(WRAITH, 0),
                    Resolve,
                    ME.life(20),
                    ME.has(Zone::Graveyard, WRAITH, 1),
                ]),
        ];
}

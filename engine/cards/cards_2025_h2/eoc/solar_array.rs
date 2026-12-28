// Generated from the card store by `just card header`: notes go below the end marker.
//! Solar Array {3}
//! Artifact
//!
//! {T}: Add one mana of any color. When you next cast an artifact spell this turn, that spell gains
//! sunburst. (If it's a creature, it enters with a +1/+1 counter on it for each color of mana spent
//! to cast it. Otherwise, it enters with that many charge counters on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::grant_spell_ability;

const GRANT_SUNBURST: KeywordEffect = grant_spell_ability(Objects::TriggeredOn, 0);

pub static CARD: CardDef =
    Printed::SolarArray
        .abilities(
            &[
                Ability::mana_then(
                    Cost::part(&CostPart::TAP),
                    &sequence(&[add_mana(you(), ManaSet::any_color(1)), delay(1)]),
                ),
                Ability::triggered(
                    &const {
                        Trigger::casts(Players::You, Filter::Types(Types::ARTIFACT))
                            .next_this_turn()
                    },
                )
                .effect(&Effect::Keyword(&GRANT_SUNBURST)),
            ],
        )
        .grants(&[Ability::sunburst()])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARRAY: &str = Card::SolarArray;
    const PRISM: &str = Card::PentadPrism;

    pub const SCENARIOS: &[Scenario] = &[
        // The Arrays pay for Pentad Prism with mana of two colors, and it is the next artifact
        // spell cast after each was tapped. With its own sunburst it has three instances of it.
        Scenario::new("Two Solar Arrays give the next artifact spell sunburst twice")
            .interaction(&[PRISM])
            .hand(P0, &[PRISM])
            .battlefield(P0, &[ARRAY, ARRAY])
            .actions(&[
                ME.casts(PRISM),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                ME.counters(PRISM, CounterKind::Charge, 6),
            ]),
    ];
}

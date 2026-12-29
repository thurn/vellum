// Generated from the card store by `just card header`: notes go below the end marker.
//! Berta, Wise Extrapolator {2}{G}{U}
//! Legendary Creature — Frog Druid, 1/4
//!
//! Increment (Whenever you cast a spell, if the amount of mana you spent is greater than this
//! creature's power or toughness, put a +1/+1 counter on this creature.)
//! Whenever one or more +1/+1 counters are put on Berta, add one mana of any color.
//! {X}, {T}: Create a 0/0 green and blue Fractal creature token and put X +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Berta, Wise Extrapolator
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::BertaWiseExtrapolator
    .abilities(&[
        Ability::increment(),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .effect(&add_mana_of_one_color(you(), Amount::Fixed(1))),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
        ])),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&FRACTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BERTA: &str = "Berta, Wise Extrapolator";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Berta's Fractal dies when X is zero")
        .battlefield(P0, &[BERTA, Card::Forest, Card::Forest])
        .actions(&[
            ME.activates(BERTA, 2),
            ME.x(0),
            Resolve,
            ME.controls("Fractal Token", 0),
        ])];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Wickersmith's Tools {3}
//! Artifact
//!
//! Whenever one or more -1/-1 counters are put on a creature, put a charge counter on this
//! artifact.
//! {T}: Add one mana of any color.
//! {5}, {T}, Sacrifice this artifact: Create X tapped 2/2 colorless Scarecrow artifact creature
//! tokens, where X is the number of charge counters on this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wickersmith's Tools
static SCARECROW: CardDef = Token::ScarecrowToken.card();

pub static CARD: CardDef = Printed::WickersmithsTools
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::MinusOne),
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .batched()
            },
        )
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &SCARECROW,
                Amount::Counters(Objects::This, CounterKind::Charge),
                Arrival::TAPPED,
            )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SCARECROW]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

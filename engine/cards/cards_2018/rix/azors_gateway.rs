// Generated from the card store by `just card header`: notes go below the end marker.
//! Azor's Gateway {2}
//! Legendary Artifact
//!
//! {1}, {T}: Draw a card, then exile a card from your hand. If cards with five or more different
//! mana values are exiled with Azor's Gateway, you gain 5 life, untap Azor's Gateway, and transform
//! it.
//!
//! Sanctum of the Sun
//! Legendary Land
//!
//! (Transforms from Azor's Gateway.)
//! {T}: Add X mana of any one color, where X is your life total.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIVE_MANA_VALUES: Condition = Condition::Compare(
    Amount::Distinct(Quality::ManaValue, &Objects::ExiledWithThis),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = card_with_shape(
    Card::AzorsGateway,
    PrintedShape::AzorsGateway,
    &[
        Printed::AzorsGateway.abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            choose(
                you(),
                hand_of(&Players::You),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
            if_then(
                FIVE_MANA_VALUES,
                &sequence(&[
                    gain_life(you(), 5),
                    Effect::Untap(this()),
                    transform(this()),
                ]),
            ),
        ]))]),
        Printed::SanctumOfTheSun.abilities(&[Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Life(Players::You))],
        )
        .where_x()]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

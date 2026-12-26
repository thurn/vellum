// Generated from the card store by `just card header`: notes go below the end marker.
//! Search for Azcanta {1}{U}
//! Legendary Enchantment
//!
//! At the beginning of your upkeep, surveil 1. Then if you have seven or more cards in your
//! graveyard, you may transform Search for Azcanta. (Look at the top card of your library. You may
//! put that card into your graveyard.)
//!
//! Azcanta, the Sunken Ruin
//! Legendary Land
//!
//! (Transforms from Search for Azcanta.)
//! {T}: Add {U}.
//! {2}{U}, {T}: Look at the top four cards of your library. You may reveal a noncreature, nonland
//! card from among them and put it into your hand. Put the rest on the bottom of your library in
//! any order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SearchForAzcanta,
    PrintedShape::SearchForAzcanta,
    &[
        Printed::SearchForAzcanta
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        surveil(you(), 1),
                        if_then(
                            Condition::Compare(
                                Amount::Count(&graveyard_of(&Players::You)),
                                Comparison::AtLeast,
                                Amount::Fixed(7),
                            ),
                            &may(you(), &transform(this())),
                        ),
                    ]),
                ),
            ])
            .wordings(&[Wording::of(0).joined(&[Join::StopThen])]),
        Printed::AzcantaTheSunkenRuin.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
            Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP])).effect(&dig(
                you(),
                4,
                Taken::Choose(&may_reveal_into_hand(Filter::All(&[
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ]))),
                LibraryOrder::Any,
            )),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

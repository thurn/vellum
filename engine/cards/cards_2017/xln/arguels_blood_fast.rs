// Generated from the card store by `just card header`: notes go below the end marker.
//! Arguel's Blood Fast {1}{B}
//! Legendary Enchantment
//!
//! {1}{B}, Pay 2 life: Draw a card.
//! At the beginning of your upkeep, if you have 5 or less life, you may transform Arguel's Blood
//! Fast.
//!
//! Temple of Aclazotz
//! Legendary Land
//!
//! (Transforms from Arguel's Blood Fast.)
//! {T}: Add {B}.
//! {T}, Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (unread b8d646634bee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ArguelsBloodFast,
    PrintedShape::ArguelsBloodFast,
    &[
        Printed::ArguelsBloodFast.abilities(&[
            Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::Life(2)]))
                .effect(&draw(you(), 1)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtMost,
                    Amount::Fixed(5),
                ))
                .effect(&may(you(), &transform(this()))),
        ]),
        Printed::TempleOfAclazotz.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
            Ability::activated(Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ]))
            .effect(&Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
            }),
        ]),
    ],
);

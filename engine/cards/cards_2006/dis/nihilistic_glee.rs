// Generated from the card store by `just card header`: notes go below the end marker.
//! Nihilistic Glee {2}{B}{B}
//! Enchantment
//!
//! {2}{B}, Discard a card: Target opponent loses 1 life and you gain 1 life.
//! Hellbent — {1}, Pay 2 life: Draw a card. Activate only if you have no cards in hand.
// End of the generated card header.
// Provisional (unread 50a438d7ae48, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NihilisticGlee
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::Life(2)]))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(1, "Hellbent")])
    .card();

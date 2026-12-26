// Generated from the card store by `just card header`: notes go below the end marker.
//! Iymrith, Desert Doom {3}{U}{U}
//! Legendary Creature — Dragon, 5/5
//!
//! Flying
//! Iymrith has ward {4} as long as it's untapped.
//! Whenever Iymrith deals combat damage to a player, draw a card. Then if you have fewer than three
//! cards in hand, draw cards equal to the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IymrithDesertDoom
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&hand_of(&Players::You)),
                    Comparison::LessThan,
                    Amount::Fixed(3),
                ),
                &Effect::Draw {
                    player: you(),
                    count: Amount::Difference(
                        &Amount::Fixed(3),
                        &Amount::Count(&hand_of(&Players::You)),
                    ),
                },
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .grants(&[Ability::ward(Cost::mana(mana("{4}")))])
    .card();

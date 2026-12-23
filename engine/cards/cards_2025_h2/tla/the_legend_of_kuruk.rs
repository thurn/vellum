// Generated from the card store by `just card header`: notes go below the end marker.
//! The Legend of Kuruk {2}{U}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Scry 2, then draw a card.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Avatar Kuruk
//! Legendary Creature — Avatar, 4/3
//!
//! Whenever you cast a spell, create a 1/1 colorless Spirit creature token with "This token can't
//! block or be blocked by non-Spirit creatures."
//! Exhaust — Waterbend {20}: Take an extra turn after this one. (While paying a waterbend cost, you
//! can tap your artifacts and creatures to help. Each one pays for {1}. Activate each exhaust
//! ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::SPIRIT_AMONG_SPIRITS;

pub static CARD: CardDef =
    card_with_shape(
        Card::TheLegendOfKuruk,
        PrintedShape::TheLegendOfKuruk,
        &[
            Printed::TheLegendOfKuruk.abilities(&[
                Ability::chapters::<1, 2>().effect(&sequence(&[scry(you(), 2), draw(you(), 1)])),
                Ability::chapter(3).effect(&sequence(&[
                    exile(this()),
                    return_transformed_under(those(), you()),
                ])),
            ]),
            Printed::AvatarKuruk.abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
                    .effect(&create_tokens(you(), &SPIRIT_AMONG_SPIRITS, 1)),
                Ability::activated(Cost::of(ManaCost::generic(20), &[CostPart::waterbend(20)]))
                    .effect(&extra_turn(you()))
                    .exhaust(),
            ]),
        ],
    )
    .creating(&[&SPIRIT_AMONG_SPIRITS]);

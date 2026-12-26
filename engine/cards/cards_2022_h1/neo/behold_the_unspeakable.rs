// Generated from the card store by `just card header`: notes go below the end marker.
//! Behold the Unspeakable {3}{U}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Creatures you don't control get -2/-0 until your next turn.
//! II — If you have one or fewer cards in hand, draw four cards. Otherwise, scry 2, then draw two
//! cards.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Vision of the Unspeakable
//! Enchantment Creature — Spirit, 0/0
//!
//! Flying, trample
//! This creature gets +1/+1 for each card in your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));

pub static CARD: CardDef = card_with_shape(
    Card::BeholdTheUnspeakable,
    PrintedShape::BeholdTheUnspeakable,
    &[
        Printed::BeholdTheUnspeakable.abilities(&[
            Ability::chapter(1).effect(&modify(
                permanents(Filter::All(&[creature(), Filter::Not(&yours())])),
                &[Modification::ModifyPt(-2, 0)],
                Duration::UntilYourNextTurn,
            )),
            Ability::chapter(2).effect(&if_else(
                Condition::Compare(
                    Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
                    Comparison::AtMost,
                    Amount::Fixed(1),
                ),
                &draw(you(), 4),
                &sequence(&[scry(you(), 2), draw(you(), 2)]),
            )),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::VisionOfTheUnspeakable
            .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::plus_pt_by(&HAND, &HAND)],
            })]),
    ],
);

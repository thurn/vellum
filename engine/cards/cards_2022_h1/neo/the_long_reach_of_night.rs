// Generated from the card store by `just card header`: notes go below the end marker.
//! The Long Reach of Night {3}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Each opponent sacrifices a creature of their choice unless they discard a card.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Animus of Night's Reach
//! Enchantment Creature — Spirit, 0/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number of
//! creature cards in defending player's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TheLongReachOfNight,
    PrintedShape::TheLongReachOfNight,
    &[
        Printed::TheLongReachOfNight.abilities(&[
            Ability::chapters::<1, 2>().effect(&each_may_pay(
                each_opponent(),
                Cost::part(&CostPart::discard(Filter::Any)),
                &sacrifice_chosen(Players::Unpaid, creature(), 1),
            )),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::AnimusOfNightsReach
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::triggered(&Trigger::ATTACKS).effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::DefendingPlayer,
                        creature(),
                    )),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ))]),
    ],
);

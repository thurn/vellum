// Generated from the card store by `just card header`: notes go below the end marker.
//! Kumano Faces Kakkazan {R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — This Saga deals 1 damage to each opponent and each planeswalker they control.
//! II — When you next cast a creature spell this turn, that creature enters with an additional
//! +1/+1 counter on it.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Etching of Kumano
//! Enchantment Creature — Human Shaman, 2/2
//!
//! Haste
//! If a creature dealt damage this turn by a source you controlled would die, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BURNED: Filter = Filter::All(&[creature(), Filter::DealtDamageByMatchingThisTurn(&yours())]);

pub static CARD: CardDef = card_with_shape(
    Card::KumanoFacesKakkazan,
    PrintedShape::KumanoFacesKakkazan,
    &[
        Printed::KumanoFacesKakkazan.abilities(&[
            Ability::chapter(1).effect(&Effect::DealDamage {
                to: Recipients::Both(
                    Players::EachOpponent,
                    permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::EachOpponent),
                    ])),
                ),
                amount: Amount::Fixed(1),
            }),
            Ability::chapter(2).effect(&delay(3)),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
            Ability::triggered(&Trigger::casts(Players::You, creature()).next_this_turn()).effect(
                &enters_with_additional(
                    Objects::TriggeredOn,
                    CounterKind::PlusOne,
                    Amount::Fixed(1),
                ),
            ),
        ]),
        Printed::EtchingOfKumano
            .keywords(Keywords::HASTE)
            .abilities(&[Ability::replacing(&Replacement::exiles_dying(&BURNED))]),
    ],
);

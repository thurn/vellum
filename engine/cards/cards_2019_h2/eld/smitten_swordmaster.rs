// Generated from the card store by `just card header`: notes go below the end marker.
//! Smitten Swordmaster {1}{B}
//! Creature — Human Knight, 2/1
//!
//! Lifelink
//!
//! Curry Favor {B}
//! Sorcery — Adventure
//!
//! You gain X life and each opponent loses X life, where X is the number of Knights you control.
// End of the generated card header.
// Provisional (unread 05c7b96a4993, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SmittenSwordmaster,
    PrintedShape::SmittenSwordmaster,
    &[
        Printed::SmittenSwordmaster.keywords(Keywords::LIFELINK),
        Printed::CurryFavor
            .abilities(&[Ability::spell().where_x().effect(&sequence(&[
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Knight),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Knight),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::And])]),
    ],
);

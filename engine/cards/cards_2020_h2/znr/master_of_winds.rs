// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Winds {2}{U}{U}
//! Creature — Sphinx Wizard, 1/4
//!
//! Flying
//! When this creature enters, draw two cards, then discard a card.
//! Whenever you cast an instant, sorcery, or Wizard spell, you may have this creature's base power
//! and toughness become 4/1 or 1/4 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
            Filter::Subtype(Subtype::Wizard),
        ])
    },
);

pub static CARD: CardDef = Printed::MasterOfWinds
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        Ability::triggered(&CAST).effect(&may(
            you(),
            &one_of(&[
                modify(
                    this(),
                    &[Modification::SetBasePt(
                        &Amount::Fixed(4),
                        &Amount::Fixed(1),
                    )],
                    Duration::EndOfTurn,
                ),
                modify(
                    this(),
                    &[Modification::SetBasePt(
                        &Amount::Fixed(1),
                        &Amount::Fixed(4),
                    )],
                    Duration::EndOfTurn,
                ),
            ]),
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

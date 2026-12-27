// Generated from the card store by `just card header`: notes go below the end marker.
//! Skinshifter {1}{G}
//! Creature — Human Shaman, 1/1
//!
//! {G}: Choose one. Activate only once each turn.
//! • Until end of turn, this creature becomes a Rhino with base power and toughness 4/4 and gains
//! trample.
//! • Until end of turn, this creature becomes a Bird with base power and toughness 2/2 and gains
//! flying.
//! • Until end of turn, this creature becomes a Plant with base power and toughness 0/8.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SubtypeWord;

pub static CARD: CardDef = Printed::Skinshifter
    .abilities(&[Ability::activated_modal(
        Cost::mana(mana("{G}")),
        &Modal::choose_one(&[
            Mode::new(
                &modify(
                    this(),
                    &[
                        Modification::SetSubtypeWord(SubtypeWord::new(Subtype::Rhino)),
                        Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &modify(
                    this(),
                    &[
                        Modification::SetSubtypeWord(SubtypeWord::new(Subtype::Bird)),
                        Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &modify(
                    this(),
                    &[
                        Modification::SetSubtypeWord(SubtypeWord::new(Subtype::Plant)),
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(8)),
                    ],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ]),
    )
    .once_each_turn()])
    .card();

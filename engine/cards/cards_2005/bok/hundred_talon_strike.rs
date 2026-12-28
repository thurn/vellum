// Generated from the card store by `just card header`: notes go below the end marker.
//! Hundred-Talon Strike {W}
//! Instant — Arcane
//!
//! Target creature gets +1/+0 and gains first strike until end of turn.
//! Splice onto Arcane—Tap an untapped white creature you control. (As you cast an Arcane spell, you
//! may reveal this card from your hand and pay its splice cost. If you do, add this card's effects
//! to that spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::HundredTalonStrike
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::splice_onto_cost(
            &ARCANE,
            Cost::of_parts(&[CostPart::tap_n(
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::WHITE),
                ]),
                1,
            )]),
        ),
    ])
    .card();

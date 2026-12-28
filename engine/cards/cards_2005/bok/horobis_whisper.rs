// Generated from the card store by `just card header`: notes go below the end marker.
//! Horobi's Whisper {1}{B}{B}
//! Instant — Arcane
//!
//! If you control a Swamp, destroy target nonblack creature.
//! Splice onto Arcane—Exile four cards from your graveyard. (As you cast an Arcane spell, you may
//! reveal this card from your hand and pay its splice cost. If you do, add this card's effects to
//! that spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::HorobisWhisper
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &destroy(target()),
            )),
        Ability::splice_onto_cost(
            &ARCANE,
            Cost::of_parts(&[CostPart::exile(4, Zone::Graveyard, Filter::Any)]),
        ),
    ])
    .card();

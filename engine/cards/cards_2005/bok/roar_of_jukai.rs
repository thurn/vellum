// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of Jukai {2}{G}
//! Instant — Arcane
//!
//! If you control a Forest, each blocked creature gets +2/+2 until end of turn.
//! Splice onto Arcane—An opponent gains 5 life. (As you cast an Arcane spell, you may reveal this
//! card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::RoarOfJukai
    .abilities(&[
        Ability::spell().effect(&if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Blocked,
                ])),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
        )),
        Ability::splice_onto_cost(&ARCANE, Cost::of_parts(&[CostPart::OpponentGainsLife(5)])),
    ])
    .card();

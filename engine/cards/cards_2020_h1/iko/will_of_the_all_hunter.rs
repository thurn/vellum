// Generated from the card store by `just card header`: notes go below the end marker.
//! Will of the All-Hunter {1}{W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If it's blocking, instead put two +1/+1 counters
//! on it.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WillOfTheAllHunter
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&if_else(
                Condition::Is(Objects::Target(SpecIx::new(0)), Filter::Blocking),
                &add_counters(target(), CounterKind::PlusOne, 2),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            )),
        Ability::cycling(mana("{2}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

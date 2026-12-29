// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumaret's Favor {1}{G}
//! Instant
//!
//! Infusion — When you cast this spell, copy it if you gained life this turn. You may choose new
//! targets for the copy.
//! Target creature gets +2/+4 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumaretsFavor
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&if_then(
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &copy_spell(Objects::This),
            )),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 4)],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .flavor_words(&[FlavorWord::new(0, "Infusion")])
    .card();

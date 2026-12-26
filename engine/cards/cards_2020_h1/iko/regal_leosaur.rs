// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Leosaur {R}{W}
//! Creature — Dinosaur Cat, 2/2
//!
//! Mutate {1}{R/W}{R/W} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Whenever this creature mutates, other creatures you control get +2/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegalLeosaur
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{1}{R/W}{R/W}"), 1)])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Moment of Glory {W}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. If this spell was cast from a graveyard,
//! also put a +1/+1 counter on each other creature you control.
//! Flashback {4}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN: Objects = target();

pub static CARD: CardDef = Printed::MomentOfGlory
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{W}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            if_then(
                Condition::CastFrom(Objects::This, Zone::Graveyard),
                &add_counters(
                    permanents(Filter::All(&[
                        creature(),
                        yours(),
                        Filter::Not(&Filter::OneOf(&CHOSEN)),
                    ])),
                    CounterKind::PlusOne,
                    1,
                ),
            ),
        ]))])
    .card();

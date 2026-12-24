// Generated from the card store by `just card header`: notes go below the end marker.
//! Synchronized Charge {1}{G}
//! Sorcery
//!
//! Distribute two +1/+1 counters among one or two target creatures you control. Creatures you
//! control with counters on them gain vigilance and trample until end of turn.
//! Harmonize {4}{G} (You may cast this card from your graveyard for its harmonize cost. You may tap
//! a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COUNTERED: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::WithCounter(None),
]));

pub static CARD: CardDef = Printed::SynchronizedCharge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])).range(1, 2))
        .effect(&sequence(&[
            distribute_counters(CounterKind::PlusOne, 2),
            modify(
                COUNTERED,
                &[Modification::AddKeywords(
                    Keywords::VIGILANCE.union(Keywords::TRAMPLE),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .casting(&[CastingOption::harmonize(mana("{4}{G}"))])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Increasing Savagery {2}{G}{G}
//! Sorcery
//!
//! Put five +1/+1 counters on target creature. If this spell was cast from a graveyard, put ten
//! +1/+1 counters on that creature instead.
//! Flashback {5}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IncreasingSavagery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::CastFrom(Objects::This, Zone::Graveyard),
            &add_counters(target(), CounterKind::PlusOne, 10),
            &add_counters(target(), CounterKind::PlusOne, 5),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{G}{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

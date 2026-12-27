//! Spell mastery, an ability word, which has no rule of its own (see CR 207.2c).

use crate::effect::build::cards_in;
use crate::{Amount, Comparison, Condition, Filter, Objects, Players, Types, Zone};

const YOUR_INSTANTS_AND_SORCERIES: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
);

/// Your graveyard has at least two instant and/or sorcery cards. Each card counts once, whatever
/// its types. The condition is read when what says it asks: as the instruction is carried out
/// ([CR 608.2h]), or as something would counter the spell. A spell never counts itself, because it
/// is still on the stack then.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const fn spell_mastery() -> Condition {
    Condition::Compare(
        Amount::Count(&YOUR_INSTANTS_AND_SORCERIES),
        Comparison::AtLeast,
        Amount::Fixed(2),
    )
}

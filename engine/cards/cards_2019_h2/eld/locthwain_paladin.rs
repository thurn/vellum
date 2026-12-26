// Generated from the card store by `just card header`: notes go below the end marker.
//! Locthwain Paladin {3}{B}
//! Creature — Human Knight, 3/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Adamant — If at least three black mana was spent to cast this spell, this creature enters with a
//! +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LocthwainPaladin
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::SpentMana(mana("{B}{B}{B}")))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

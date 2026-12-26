// Generated from the card store by `just card header`: notes go below the end marker.
//! Cauldron's Gift {4}{B}
//! Sorcery
//!
//! Adamant — If at least three black mana was spent to cast this spell, mill four cards.
//! You may choose a creature card in your graveyard. If you do, return it to the battlefield with
//! an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::CauldronsGift
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(Condition::SpentMana(mana("{B}{B}{B}")), &mill(you(), 4)),
        may_choose(
            you(),
            cards_in(Zone::Graveyard, &Players::You, creature()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        if_then(
            if_you_do(),
            &put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

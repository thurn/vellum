// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Cryomancer {2}{U}
//! Legendary Enchantment
//!
//! When Way of the Cryomancer enters, empower Jace 5. (Put five loyalty counters on a Jace token
//! you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Planeswalkers you control have "[−3]: When you next cast an instant or sorcery spell this turn,
//! copy that spell. You may choose new targets for the copy."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayOfTheCryomancer
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(5))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(3)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .grants(&[Ability::activated(Cost::loyalty(-3)).effect(&delay(2))])
    .card()
    .creating(&[&JACE_TOKEN]);

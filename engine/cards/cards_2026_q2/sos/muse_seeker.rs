// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse Seeker {1}{U}
//! Creature — Elf Wizard, 1/2
//!
//! Opus — Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless
//! five or more mana was spent to cast that spell.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuseSeeker
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                draw(you(), 1),
                if_then(
                    Condition::Not(&Condition::Compare(
                        Amount::ManaSpent(Objects::TriggeredOn),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    )),
                    &discard(you(), 1),
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .flavor_words(&[FlavorWord::new(0, "Opus")])
    .card();

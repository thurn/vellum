// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromancer Ascension {1}{R}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell that has the same name as a card in your
//! graveyard, you may put a quest counter on this enchantment.
//! Whenever you cast an instant or sorcery spell while this enchantment has two or more quest
//! counters on it, you may copy that spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyromancerAscension
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::SameNameAs(&Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: &Players::You,
                    filter: Filter::Any,
                }),
            ]),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Quest, 1))),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .triggers_while(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&may(you(), &copy_spell(Objects::TriggeredOn))),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop]).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
    ])])
    .card();

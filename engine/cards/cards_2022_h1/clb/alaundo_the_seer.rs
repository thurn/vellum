// Generated from the card store by `just card header`: notes go below the end marker.
//! Alaundo the Seer {2}{G}{U}
//! Legendary Creature — Human Shaman, 3/5
//!
//! {T}: Draw a card, then exile a card from your hand and put a number of time counters on it equal
//! to its mana value. It gains "When the last time counter is removed from this card, if it's
//! exiled, you may cast it without paying its mana cost. If you cast a creature spell this way, it
//! gains haste until end of turn." Then remove a time counter from each other card you own in
//! exile.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::gain_in_exile;
use vellum_card::{Subject, TriggerEvent};

/// "Each card you own in exile".
const YOUR_EXILED_CARDS: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::Owned(&Players::You),
};

/// "If you cast a creature spell this way".
const CAST_A_CREATURE_SPELL: Condition = Condition::All(&[
    Condition::Did,
    Condition::Is(Objects::Those, Filter::Types(Types::CREATURE)),
]);

pub static CARD: CardDef = Printed::AlaundoTheSeer
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        draw(you(), 1),
        choose(
            you(),
            hand_of(&you()),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Exile, Place::None),
        ),
        exile(those()),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::Time,
            count: Amount::ManaValue(Objects::Those),
        },
        Effect::Keyword(&const { gain_in_exile(those(), 0) }),
        remove_counters(
            Objects::ExceptThose(&YOUR_EXILED_CARDS),
            CounterKind::Time,
            1,
        ),
    ]))])
    .grants(&[Ability::triggered(&Trigger::of(
        TriggerEvent::LastCounterRemoved(CounterKind::Time),
        Subject::This,
    ))
    .in_zones(ZoneSet::EXILE)
    .effect(&sequence(&[
        may_cast_free(you(), this()),
        if_then(
            CAST_A_CREATURE_SPELL,
            &modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();

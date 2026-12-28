// Generated from the card store by `just card header`: notes go below the end marker.
//! Decree of Silence {6}{U}{U}
//! Enchantment
//!
//! Whenever an opponent casts a spell, counter that spell and put a depletion counter on this
//! enchantment. If there are three or more depletion counters on this enchantment, sacrifice it.
//! Cycling {4}{U}{U} ({4}{U}{U}, Discard this card: Draw a card.)
//! When you cycle this card, you may counter target spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DecreeOfSilence
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&sequence(
            &[
                counter(Objects::TriggeredOn),
                add_counters(this(), CounterKind::Depletion, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Depletion),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &sacrifice(this()),
                ),
            ],
        )),
        Ability::cycling(mana("{4}{U}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::spell())
            .effect(&may(you(), &counter(target()))),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop]).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (2, Reference::Name),
        (3, Reference::It),
    ])])
    .card();

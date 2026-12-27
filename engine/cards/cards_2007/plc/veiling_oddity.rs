// Generated from the card store by `just card header`: notes go below the end marker.
//! Veiling Oddity {3}{U}
//! Creature — Illusion, 2/3
//!
//! Suspend 4—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it
//! with four time counters on it. At the beginning of your upkeep, remove a time counter. When the
//! last is removed, you may cast it without paying its mana cost. It has haste.)
//! When the last time counter is removed from this card while it's exiled, creatures can't be
//! blocked this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ZoneSet;

pub static CARD: CardDef = Printed::VeilingOddity
    .abilities(&[
        Ability::suspend(4, mana("{1}{U}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::last_counter_removed(CounterKind::Time))
            .in_zones(ZoneSet::of(Zone::Exile))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(permanents(Filter::Types(Types::CREATURE))),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

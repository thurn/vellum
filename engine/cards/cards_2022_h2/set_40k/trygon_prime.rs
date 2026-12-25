// Generated from the card store by `just card header`: notes go below the end marker.
//! Trygon Prime {2}{G}{U}
//! Creature — Tyranid, 4/4
//!
//! Subterranean Assault — Whenever this creature attacks, put a +1/+1 counter on it and a +1/+1
//! counter on up to one other target attacking creature. That creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread efb1de84a98b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrygonPrime
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )
            .other(),
        )
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            add_counters(target(), CounterKind::PlusOne, 1),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared]).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Subterranean Assault")])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Infuse with the Elements {3}{G}
//! Instant
//!
//! Converge — Put X +1/+1 counters on target creature, where X is the number of colors of mana
//! spent to cast this spell. That creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread fae9f51901c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfuseWithTheElements
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Paid(PaidAmount::ColorsSpent),
            },
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

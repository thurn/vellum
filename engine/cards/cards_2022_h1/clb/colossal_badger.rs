// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Badger {5}{G}
//! Creature — Badger, 6/5
//!
//! When this creature enters, you gain 3 life.
//!
//! Dig Deep {1}{G}
//! Sorcery — Adventure
//!
//! Choose target creature. Mill four cards, then put a +1/+1 counter on that creature for each
//! creature card milled this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ColossalBadger,
    PrintedShape::ColossalBadger,
    &[
        Printed::ColossalBadger.abilities(&[when_enters(&gain_life(you(), 3))]),
        Printed::DigDeep
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    mill(you(), 4),
                    Effect::AddCounters {
                        objects: target(),
                        kind: CounterKind::PlusOne,
                        count: Amount::Count(&Objects::Matching(
                            &Objects::Those,
                            Filter::Types(Types::CREATURE),
                        )),
                    },
                ]))])
            .wordings(&[Wording::of(0)
                .joined(&[Join::Stop, Join::Then])
                .refers(&[(0, Reference::That(ReferenceNoun::Creature))])]),
    ],
);

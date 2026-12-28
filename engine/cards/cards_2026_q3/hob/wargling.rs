// Generated from the card store by `just card header`: notes go below the end marker.
//! Wargling {1}{G}
//! Creature — Wolf, 2/2
//!
//! Ferocious — Whenever this creature attacks while you control a creature with power 4 or greater,
//! until end of turn, this creature gets +1/+0 and creatures you control gain trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wargling
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .triggers_while(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    power_at_least(4),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            modify(
                permanents(Filter::All(&[creature(), yours()])),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Ferocious")])
    .card();

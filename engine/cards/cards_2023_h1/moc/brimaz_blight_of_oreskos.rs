// Generated from the card store by `just card header`: notes go below the end marker.
//! Brimaz, Blight of Oreskos {2}{W}{B}
//! Legendary Creature — Phyrexian Cat, 3/4
//!
//! Whenever you cast a Phyrexian creature or artifact creature spell, incubate X, where X is that
//! spell's mana value. (Create an Incubator token with X +1/+1 counters on it and "{2}: Transform
//! this token." It transforms into a 0/0 Phyrexian artifact creature.)
//! At the beginning of each end step, if a Phyrexian died under your control this turn,
//! proliferate.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Phyrexian creature or artifact creature spell".
const PHYREXIAN_OR_ARTIFACT_CREATURE: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Subtype(Subtype::Phyrexian),
        Filter::Types(Types::CREATURE),
    ]),
    Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
]);

pub static CARD: CardDef = Printed::BrimazBlightOfOreskos
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, PHYREXIAN_OR_ARTIFACT_CREATURE) })
            .where_x()
            .effect(&Effect::Keyword(&crate::tokens::incubate(
                Amount::ManaValue(Objects::TriggeredOn),
            ))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::died(&Filter::Subtype(Subtype::Phyrexian))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::Proliferate),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);

// Generated from the card store by `just card header`: notes go below the end marker.
//! Niblis of Frost {2}{U}{U}
//! Creature — Spirit, 3/3
//!
//! Flying
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever you cast an instant or sorcery spell, tap target creature an opponent controls. That
//! creature doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 7f25a771e88a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiblisOfFrost
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();

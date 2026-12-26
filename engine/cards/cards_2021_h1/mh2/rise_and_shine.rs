// Generated from the card store by `just card header`: notes go below the end marker.
//! Rise and Shine {1}{U}
//! Sorcery
//!
//! Target noncreature artifact you control becomes a 0/0 artifact creature. Put four +1/+1 counters
//! on each artifact that became a creature this way.
//! Overload {4}{U}{U} (You may cast this spell for its overload cost. If you do, change "target" in
//! its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_ARTIFACT: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Not(&Filter::Types(Types::CREATURE)),
    Filter::Whose(&Players::You),
]);

const ANIMATION: &[Modification] = &[
    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
];

pub static CARD: CardDef = Printed::RiseAndShine
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(NONCREATURE_ARTIFACT))
            .effect(&sequence(&[
                modify(target(), ANIMATION, Duration::Indefinite),
                add_counters(those(), CounterKind::PlusOne, 4),
            ])),
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(NONCREATURE_ARTIFACT),
                ANIMATION,
                Duration::Indefinite,
            ),
            add_counters(those(), CounterKind::PlusOne, 4),
        ])),
    ])
    .casting(&[CastingOption::overload(mana("{4}{U}{U}"), 1)])
    .card();

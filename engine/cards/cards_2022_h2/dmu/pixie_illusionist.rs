// Generated from the card store by `just card header`: notes go below the end marker.
//! Pixie Illusionist {U}
//! Creature — Faerie Wizard, 1/1
//!
//! Kicker {3}{G} (You may pay an additional {3}{G} as you cast this spell.)
//! Flying
//! If this creature was kicked, it enters with two +1/+1 counters on it.
//! {T}: Target land you control becomes the basic land type of your choice until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PixieIllusionist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: true,
                }],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

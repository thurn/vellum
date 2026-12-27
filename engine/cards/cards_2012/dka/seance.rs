// Generated from the card store by `just card header`: notes go below the end marker.
//! Séance {2}{W}{W}
//! Enchantment
//!
//! At the beginning of each upkeep, you may exile target creature card from your graveyard. If you
//! do, create a token that's a copy of that card, except it's a Spirit in addition to its other
//! types. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Seance
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                may(you(), &exile(target())),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        create_copy_except(you(), those(), ExceptIx::new(0)),
                        delay_with(1, those()),
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Spirit)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

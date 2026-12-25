// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Gorgon's Kiss {B}
//! Enchantment — Case
//!
//! When this Case enters, destroy up to one target creature that was dealt damage this turn.
//! To solve — Three or more creature cards were put into graveyards from anywhere this turn. (If
//! unsolved, solve at the beginning of your end step.)
//! Solved — This Case is a 4/4 Gorgon creature with deathtouch and lifelink in addition to its
//! other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseOfTheGorgonsKiss
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::DealtDamageThisTurn]),
            ))
            .effect(&destroy(target())),
        Ability::to_solve(&Condition::Compare(
            Amount::Tally(
                Players::EachPlayer,
                Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                    &Filter::All(&[creature(), Filter::Not(&Filter::Token)]),
                    None,
                )),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Gorgon),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::AddKeywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK)),
            ],
        })
        .solved(),
    ])
    .card();

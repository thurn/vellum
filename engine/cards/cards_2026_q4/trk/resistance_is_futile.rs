// Generated from the card store by `just card header`: notes go below the end marker.
//! Resistance Is Futile {1}{B}
//! Sorcery
//!
//! Choose one —
//! • Destroy target nonartifact creature.
//! • Return target artifact creature card with mana value 3 or less from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResistanceIsFutile
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]))],
        ),
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    mana_value_at_most(3),
                    Filter::Whose(&Players::You),
                ]),
            )],
        ),
    ]))])
    .card();

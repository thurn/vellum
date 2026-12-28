// Generated from the card store by `just card header`: notes go below the end marker.
//! Fantastic Elasticity {2}{U}
//! Sorcery
//!
//! Choose one —
//! • Return target nonland permanent to its owner's hand.
//! • Return target instant or sorcery card from your graveyard to your hand.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FantasticElasticity
    .abilities(&[
        Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )],
            ),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::AnyOf(&[
                        Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                        Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                    ]),
                )],
            ),
        ])),
        Ability::rebound(),
    ])
    .card();

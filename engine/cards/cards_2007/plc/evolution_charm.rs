// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolution Charm {1}{G}
//! Instant
//!
//! Choose one —
//! • Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! • Return target creature card from your graveyard to your hand.
//! • Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvolutionCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
            &[],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();

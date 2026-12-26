// Generated from the card store by `just card header`: notes go below the end marker.
//! You Happen On a Glade {2}{G}
//! Instant
//!
//! Choose one —
//! • Journey On — Search your library for up to two basic land cards, reveal them, put them into
//! your hand, then shuffle.
//! • Make Camp — Return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::YouHappenOnAGlade
    .abilities(&[Ability::modal(&Modal::choose_one(&[
            Mode::new(
                &Effect::Search {
                    player: Players::You,
                    filter: Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    count: Amount::Fixed(2),
                    found: Found::RevealToHand,
                },
                &[],
            )
            .costed(ManaCost::NONE, Some("Journey On")),
            Mode::new(
                &return_to_hand(target()),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::PERMANENT), Filter::Whose(&Players::You)]),
                )],
            )
            .costed(ManaCost::NONE, Some("Make Camp")),
    ]))])
    .card();

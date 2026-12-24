// Generated from the card store by `just card header`: notes go below the end marker.
//! One Last Job {2}{W}
//! Sorcery
//!
//! Spree (Choose one or more additional costs.)
//! + {2} — Return target creature card from your graveyard to the battlefield.
//! + {1} — Return target Mount or Vehicle card from your graveyard to the battlefield.
//! + {1} — Return target Aura or Equipment card from your graveyard to the battlefield attached to
//!   a creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneLastJob
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ]))],
        )
        .costed(mana("{2}"), None),
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Mount),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                yours(),
            ]))],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &put_onto_attached(
                &onto_battlefield(target()),
                &Filter::All(&[creature(), yours()]),
            ),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::Subtype(Subtype::Equipment),
                ]),
                yours(),
            ]))],
        )
        .costed(mana("{1}"), None),
    ]))])
    .card();

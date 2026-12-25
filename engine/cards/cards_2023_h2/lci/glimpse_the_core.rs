// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Core {1}{G}
//! Sorcery
//!
//! Choose one —
//! • Search your library for a basic Forest card, put that card onto the battlefield tapped, then
//! shuffle.
//! • Return target Cave card from your graveyard to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURN_TAPPED: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::GlimpseTheCore
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &search(
                you(),
                Filter::All(&[
                    Filter::Supertypes(Supertypes::BASIC),
                    Filter::Subtype(Subtype::Forest),
                ]),
                Found::OntoBattlefieldTapped,
            ),
            &[],
        ),
        Mode::new(
            &put_onto_battlefield(&RETURN_TAPPED),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::Subtype(Subtype::Cave),
                yours(),
            ]))],
        ),
    ]))])
    .card();

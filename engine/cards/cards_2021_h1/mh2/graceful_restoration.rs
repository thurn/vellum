// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Restoration {3}{W}{B}
//! Sorcery
//!
//! Choose one —
//! • Return target creature card from your graveyard to the battlefield with an additional +1/+1
//! counter on it.
//! • Return up to two target creature cards with power 2 or less from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GracefulRestoration
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))],
        ),
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            )],
        ),
    ]))])
    .card();

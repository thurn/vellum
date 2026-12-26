// Generated from the card store by `just card header`: notes go below the end marker.
//! Settle the Wreckage {2}{W}{W}
//! Instant
//!
//! Exile all attacking creatures target player controls. That player may search their library for
//! that many basic land cards, put those cards onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::SettleTheWreckage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            exile(permanents_controlled_by(
                &target_player(),
                Filter::All(&[creature(), Filter::Attacking]),
            )),
            may(
                target_player(),
                &Effect::Search {
                    player: target_player(),
                    filter: BASIC_LAND,
                    count: Amount::ThatMany,
                    found: Found::OntoBattlefieldTapped,
                },
            ),
        ]))])
    .card();

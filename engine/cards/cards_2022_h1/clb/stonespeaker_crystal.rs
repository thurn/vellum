// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonespeaker Crystal {4}
//! Artifact
//!
//! {T}: Add {C}{C}.
//! {2}, {T}, Sacrifice this artifact: Exile any number of target players' graveyards. Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonespeakerCrystal
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            // A game seats at most six players.
            .targeting(&[TargetSpec::up_to(6, TargetKind::Player, Filter::Any)])
            .effect(&sequence(&[
                exile(cards_in(
                    Zone::Graveyard,
                    &nth_target_player(0),
                    Filter::Any,
                )),
                draw(you(), 1),
            ])),
    ])
    .card();

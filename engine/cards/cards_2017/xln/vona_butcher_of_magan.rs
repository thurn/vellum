// Generated from the card store by `just card header`: notes go below the end marker.
//! Vona, Butcher of Magan {3}{W}{B}
//! Legendary Creature — Vampire Knight, 4/4
//!
//! Vigilance, lifelink
//! {T}, Pay 7 life: Destroy target nonland permanent. Activate only during your turn.
// End of the generated card header.
// Phase draft f917fdf98cf3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VonaButcherOfMagan
    .keywords(Keywords::LIFELINK.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(7)]))
            .during_your_turn()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
    ])
    .card();

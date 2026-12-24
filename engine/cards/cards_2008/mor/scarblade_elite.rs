// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarblade Elite {B}{B}
//! Creature — Elf Assassin, 2/2
//!
//! {T}, Exile an Assassin card from your graveyard: Destroy target creature.
// End of the generated card header.
// Provisional (unread 82350d899df8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScarbladeElite
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::exile(1, Zone::Graveyard, Filter::Subtype(Subtype::Assassin)),
    ]))
    .target(&TargetSpec::creature())
    .effect(&destroy(target()))])
    .card();

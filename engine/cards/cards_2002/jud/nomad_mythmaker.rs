// Generated from the card store by `just card header`: notes go below the end marker.
//! Nomad Mythmaker {2}{W}
//! Creature — Human Nomad Cleric, 2/2
//!
//! {W}, {T}: Put target Aura card from a graveyard onto the battlefield under your control attached
//! to a creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NomadMythmaker
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::graveyard_card(Filter::Subtype(Subtype::Aura)))
            .effect(&put_onto_attached(
                &onto_battlefield_under(target(), you()),
                &Filter::All(&[creature(), yours()]),
            ))],
    )
    .card();

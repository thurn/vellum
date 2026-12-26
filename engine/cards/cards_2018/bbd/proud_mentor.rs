// Generated from the card store by `just card header`: notes go below the end marker.
//! Proud Mentor {2}{W}
//! Creature — Human Warrior, 1/1
//!
//! Partner with Impetuous Protege (When this creature enters, target player may put Impetuous
//! Protege into their hand from their library, then shuffle.)
//! {W}, {T}: Tap target creature.
// End of the generated card header.
// Provisional (unread 30fb2d7ce48a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProudMentor
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Impetuous Protege")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Impetuous Protege"),
        )),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
    ])
    .card();

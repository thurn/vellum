// Generated from the card store by `just card header`: notes go below the end marker.
//! Ley Weaver {3}{G}
//! Creature — Human Druid, 2/2
//!
//! Partner with Lore Weaver (When this creature enters, target player may put Lore Weaver into
//! their hand from their library, then shuffle.)
//! {T}: Untap two target lands.
// End of the generated card header.
// Provisional (unread d731e4ff7146, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeyWeaver
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Lore Weaver")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Lore Weaver"))),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();

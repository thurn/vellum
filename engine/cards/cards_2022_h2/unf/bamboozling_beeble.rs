// Generated from the card store by `just card header`: notes go below the end marker.
//! Bamboozling Beeble {U}
//! Creature — Beeble, 1/1
//!
//! Protection from Robots
//! {1}, {T}: The next time target player would roll one or more dice this turn, instead they roll
//! that many dice plus one and you choose one of those rolls to ignore.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BamboozlingBeeble
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Robot),
            ))],
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Player, Filter::Any))
            .effect(&replace_until(
                &Replacement::extra_die_you_ignore(target_player()),
                Duration::EndOfTurn,
            )),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Obelisk of Alara {6}
//! Artifact
//!
//! {1}{W}, {T}: You gain 5 life.
//! {1}{U}, {T}: Draw a card, then discard a card.
//! {1}{B}, {T}: Target creature gets -2/-2 until end of turn.
//! {1}{R}, {T}: This artifact deals 3 damage to target player or planeswalker.
//! {1}{G}, {T}: Target creature gets +4/+4 until end of turn.
// End of the generated card header.
// Phase draft a55648e31d4b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObeliskOfAlara
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&gain_life(you(), 5)),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{1}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&deal_damage_to_any_target(3)),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

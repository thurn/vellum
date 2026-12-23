// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonic Screwdriver {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {1}, {T}: Untap another target artifact.
//! {2}, {T}: Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
//! {3}, {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Phase draft acdfb3ba2f2c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SonicScrewdriver
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)).other())
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

// Generated from the card store by `just card header`: notes go below the end marker.
//! Manifold Key {1}
//! Artifact
//!
//! {1}, {T}: Untap another target artifact.
//! {3}, {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread d5a8b7a5d08f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManifoldKey
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)).other())
            .effect(&Effect::Untap(target())),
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

// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage-Ring Responder {7}
//! Artifact Creature — Golem, 7/7
//!
//! This creature doesn't untap during your untap step.
//! {7}: Untap this creature.
//! Whenever this creature attacks, it deals 7 damage to target creature defending player controls.
// End of the generated card header.
// Provisional (unread e78aa4a90a15, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MageRingResponder
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{7}"))).effect(&Effect::Untap(this())),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(7),
            }),
    ])
    .card();

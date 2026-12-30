// Generated from the card store by `just card header`: notes go below the end marker.
//! Somnophore {2}{U}{U}
//! Creature — Illusion, 2/2
//!
//! Flying
//! Whenever this creature deals damage to a player, tap target creature that player controls. That
//! creature doesn't untap during its controller's untap step for as long as this creature remains
//! on the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Somnophore
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::UntapInUntapStep(target()),
                    when: When::Never,
                },
                duration: Duration::WhileSource(SourceBound::REMAINS),
            },
        ]))])
    .card();

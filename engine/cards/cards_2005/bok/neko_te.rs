// Generated from the card store by `just card header`: notes go below the end marker.
//! Neko-Te {3}
//! Artifact — Equipment
//!
//! Whenever equipped creature deals damage to a creature, tap that creature. That creature doesn't
//! untap during its controller's untap step for as long as this Equipment remains on the
//! battlefield.
//! Whenever equipped creature deals damage to a player, that player loses 1 life.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::NekoTe
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&sequence(&[
            Effect::Tap(that_card()),
            Effect::ChangeRule {
                rule: &RuleChange {
                    players: Players::You,
                    what: Governed::UntapInUntapStep(that_card()),
                    when: When::Never,
                },
                duration: Duration::WhileSource(SourceBound::REMAINS),
            },
        ])),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Player,
        ))
        .effect(&lose_life(that_player(), 1)),
        Ability::equip(mana("{2}")),
    ])
    .card();

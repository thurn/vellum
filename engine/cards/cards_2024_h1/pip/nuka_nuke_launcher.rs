// Generated from the card store by `just card header`: notes go below the end marker.
//! Nuka-Nuke Launcher {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+0 and has intimidate. (It can't be blocked except by artifact
//! creatures and/or creatures that share a color with it.)
//! Whenever equipped creature attacks, until the end of defending player's next turn, that player
//! gets two rad counters whenever they cast a spell.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::NukaNukeLauncher
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(3, 0),
                Modification::AddKeywords(Keywords::INTIMIDATE),
            ],
        }),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo) })
            .effect(&grant_trigger_about(3, defending_player())),
        Ability::equip(mana("{3}")),
        Ability::triggered(
            &Trigger::casts(Players::ThatPlayer, Filter::Any).until(Duration::EndOfTheirNextTurn),
        )
        .effect(&add_player_counters(that_player(), CounterKind::Rad, 2)),
    ])
    .card();

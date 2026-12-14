//! The triggered combat keywords afflict N, melee, dethrone, training, ingest and poisonous N,
//! as Oracle prints them.

use super::words::counted;
use crate::ability::Ability;

/// Afflict's, melee's, dethrone's, training's, ingest's or poisonous's whole ability as its
/// keyword, with Oracle's reminder text when `reminder` is set.
pub(super) fn combat_trigger_keyword(ability: &Ability, reminder: bool) -> Option<String> {
    if let Some(n) = ability.afflict_n() {
        return Some(if reminder {
            format!(
                "Afflict {n} (Whenever this creature becomes blocked, defending player loses \
                 {n} life.)"
            )
        } else {
            format!("Afflict {n}")
        });
    }
    if ability.is_melee() {
        return Some(if reminder {
            "Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each \
             opponent you attacked this combat.)"
                .to_owned()
        } else {
            "Melee".to_owned()
        });
    }
    if ability.is_dethrone() {
        return Some(if reminder {
            "Dethrone (Whenever this creature attacks the player with the most life or tied for \
             most life, put a +1/+1 counter on it.)"
                .to_owned()
        } else {
            "Dethrone".to_owned()
        });
    }
    if ability.is_training() {
        return Some(if reminder {
            "Training (Whenever this creature attacks with another creature with greater power, \
             put a +1/+1 counter on this creature.)"
                .to_owned()
        } else {
            "Training".to_owned()
        });
    }
    if ability.is_ingest() {
        return Some(if reminder {
            "Ingest (Whenever this creature deals combat damage to a player, that player \
             exiles the top card of their library.)"
                .to_owned()
        } else {
            "Ingest".to_owned()
        });
    }
    let n = ability.poisonous_n()?;
    Some(if reminder {
        let counters = counted(n, "poison counter", "poison counters");
        format!(
            "Poisonous {n} (Whenever this creature deals combat damage to a player, that player \
             gets {counters}. A player with ten or more poison counters loses the game.)"
        )
    } else {
        format!("Poisonous {n}")
    })
}

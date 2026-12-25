//! "Whenever you're dealt combat damage, the attacking player gains control of this artifact and
//! untaps it.": the player whose creatures dealt the damage is the active player, since only
//! that player's creatures attack ([CR 508.1](https://yawgatog.com/resources/magic-rules/#R5081):
//! "First, the active player declares attackers").

use super::Ctx;
use crate::Behavior;
use crate::continuous::{Duration, Modification};
use crate::effect::{Effect, Objects, Players};

impl Ctx {
    /// The clause for giving this permanent to the player who attacked, and untapping it.
    pub(super) fn taken_by_attacker(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        if !gives_to_attacker(effects) {
            return None;
        }
        let this = self.objects(Objects::This);
        Some(vec![format!(
            "the attacking player gains control of {this} and untaps it"
        )])
    }

    /// Whether the ability being written does that, so that its trigger is said of you.
    pub(super) fn is_taken_by_attacker(&self) -> bool {
        self.ability.is_some_and(|ability| {
            matches!(ability.body(), Behavior::Data(&Effect::Sequence(effects)) if gives_to_attacker(effects))
        })
    }
}

fn gives_to_attacker(effects: &[Effect]) -> bool {
    matches!(
        effects,
        [
            Effect::Modify {
                objects: Objects::This,
                modifications: [Modification::ControlBy(Players::ThatPlayer)],
                duration: Duration::Indefinite,
            },
            Effect::Untap(Objects::This),
        ]
    )
}

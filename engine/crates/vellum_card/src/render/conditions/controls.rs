//! Wording for conditions about who controls a permanent.

use crate::{Condition, Effect, Filter, Objects, Players, SpecIx, Zone};

use super::super::filters::Kind;
use super::Ctx;

impl Ctx {
    /// The antecedent of "if that artifact is put into a graveyard this way" after a
    /// destroy instruction. Its outcome includes all objects that left the battlefield,
    /// so the condition checks which zone they reached.
    pub(in crate::render) fn destroyed_target_in_graveyard(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> Option<(SpecIx, String)> {
        if condition != Condition::Is(Objects::Those, Filter::InZone(Zone::Graveyard)) {
            return None;
        }
        let previous = previous?;
        let previous = if let Effect::May { effect, .. } = previous {
            *effect
        } else {
            previous
        };
        let Effect::Destroy {
            objects: Objects::Target(target),
            ..
        } = *previous
        else {
            return None;
        };
        let spec = self.targets.get(target.index())?;
        if spec.several() {
            return None;
        }
        let noun = self.noun(super::kind_of(spec.filter), Kind::Permanent);
        Some((target, format!("that {}", noun.singular(Kind::Permanent))))
    }

    /// A condition about the controller of the permanent just put onto the battlefield.
    pub(in crate::render) fn condition_after(
        &mut self,
        condition: Condition,
        previous: Option<&Effect>,
    ) -> String {
        if let Condition::Is(Objects::Those, Filter::Whose(players)) = condition {
            let objects = match previous {
                Some(Effect::ReturnToBattlefield(objects)) => Some(*objects),
                Some(Effect::PutOntoBattlefield(onto)) => Some(onto.objects),
                _ => None,
            };
            if let Some(objects) = objects {
                let what = if self.is_plural(objects) {
                    "they"
                } else {
                    "it"
                };
                let whose = self.possessive(*players);
                return format!("{what} entered under {whose} control");
            }
        }
        self.condition(condition)
    }

    /// "you control a Wizard", "you control an artifact": at least one permanent you control.
    pub(super) fn controls_one(&mut self, objects: Objects) -> Option<String> {
        let (pool, other) = if let Objects::Other(pool) = objects {
            (*pool, true)
        } else {
            (objects, false)
        };
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = pool
        else {
            return None;
        };
        if let Filter::RingBearer(Players::You) = filter
            && !other
        {
            // The designation is its controller's, so the filter already says "you control".
            return Some("you control a Ring-bearer".to_owned());
        }
        if let Some(noun) = self.noun_without_you(filter, Kind::Permanent) {
            // "unless you control another Giant" of a card that calls itself "this
            // creature"; a card that names itself says "a red permanent other than Ajani,
            // Nacatl Avenger".
            if other && self.this.starts_with("this ") {
                return Some(format!(
                    "you control another {}",
                    noun.singular(Kind::Permanent)
                ));
            }
            let noun = noun.indefinite(Kind::Permanent);
            if other {
                Some(format!("you control {noun} other than {}", self.this))
            } else {
                Some(format!("you control {noun}"))
            }
        } else if !other && matches!(filter, Filter::ColorWords(_)) {
            let noun = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            Some(format!("any player controls {noun}"))
        } else {
            None
        }
    }
}

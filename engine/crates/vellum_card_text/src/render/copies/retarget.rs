//! The words of an effect that changes the targets of a spell or ability.

use super::{Ctx, Filter, Objects, Players};

impl Ctx {
    /// "Change the target of target spell with a single target", "you may choose new targets
    /// for target spell", "change a target of target spell or ability to this creature".
    pub(in crate::render) fn change_targets(
        &mut self,
        of: Objects,
        how: crate::TargetChange,
    ) -> String {
        match how {
            crate::TargetChange::ChangeTheTarget => {
                self.clause(Players::You, ("change", "changes"), |c| {
                    format!("the target of {}", c.objects(of))
                })
            }
            crate::TargetChange::ChangeTheTargetToPlayer => {
                let change = self.clause(Players::You, ("change", "changes"), |c| {
                    format!("the target of {}", c.objects(of))
                });
                format!("{change}. the new target must be a player")
            }
            crate::TargetChange::ChangeEveryTarget => {
                self.clause(Players::You, ("change", "changes"), |c| {
                    format!("the targets of {}", c.objects(of))
                })
            }
            // The instruction before said "that spell".
            crate::TargetChange::ChooseNew if of == Objects::TriggeredOn => {
                "you may choose new targets for the spell".to_owned()
            }
            // The spell with the ability, which the instruction before named.
            crate::TargetChange::ChooseNew if of == Objects::This => {
                "you may choose a new target for it".to_owned()
            }
            crate::TargetChange::ChooseNew => {
                format!("you may choose new targets for {}", self.objects(of))
            }
            crate::TargetChange::ChooseNewBy(by) => {
                format!("{} may choose new targets for it", self.player(by))
            }
            crate::TargetChange::ReselectAtRandomExcluding(excluding) => {
                let of = self.objects(of);
                let excluded = self.excluded_targets(*excluding);
                format!(
                    "reselect the targets of {of} at random. The new targets can't be {excluded}"
                )
            }
            // The ability has asked whether the spell or ability has a single target.
            crate::TargetChange::ReselectAtRandom => "reselect its target at random".to_owned(),
            crate::TargetChange::ChangeOneTo(to)
                if (self.ability.and_then(|ability| ability.condition()))
                    == Some(&crate::Condition::HasSingleTarget(of)) =>
            {
                self.clause(Players::You, ("change", "changes"), |c| {
                    format!("the target to {} if able", c.objects(to))
                })
            }
            crate::TargetChange::ChangeOneTo(to) => {
                self.clause(Players::You, ("change", "changes"), |c| {
                    let of = c.objects(of);
                    format!("a target of {of} to {}", c.objects(to))
                })
            }
            crate::TargetChange::ChangeSingleTargetToAnotherCreature { must_target_this } => {
                // A target that already has to target only this needs no condition: "Change the
                // target of target spell or ability that targets only this creature."
                let only_this = must_target_this
                    && self.targets.first().is_some_and(|spec| {
                        matches!(
                            spec.filter,
                            Filter::Targets {
                                what: &crate::Recipients::Permanents(Objects::This),
                                only: true,
                            }
                        )
                    });
                let of = self.objects(of);
                if only_this {
                    return format!("change the target of {of}. The new target must be a creature");
                }
                let target = if must_target_this {
                    self.this.clone()
                } else {
                    "a creature".to_owned()
                };
                format!(
                    "if {of} has only one target and that target is {target}, change that \
                     spell's target to another creature"
                )
            }
            crate::TargetChange::ChangeAllTo(to) => {
                self.clause(Players::You, ("change", "changes"), |c| {
                    let of = c.objects(of);
                    format!("the target of {of} to {}", c.objects(to))
                })
            }
        }
    }
}

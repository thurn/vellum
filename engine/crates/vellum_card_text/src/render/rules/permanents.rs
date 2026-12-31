//! What can't happen to a permanent, and how permanents untap, turn face up, crew and station.

use super::super::Ctx;
use crate::Filter;
use crate::continuous::Governed;
use crate::continuous::RuleChange;
use crate::continuous::When;
use crate::effect::Objects;

impl Ctx {
    /// What can't happen to a permanent, and how permanents untap, turn face up, crew and station.
    pub(super) fn permanent_restriction(&mut self, rule: &RuleChange, who: &str) -> String {
        match rule.what {
            // "You may choose not to untap this artifact during your untap step."
            Governed::UntapInUntapStep(objects) if rule.when == When::Optionally => {
                format!(
                    "you may choose not to untap {} during your untap step",
                    self.objects(objects)
                )
            }
            Governed::UntapInUntapStep(objects) => self.stays_tapped(rule.what, objects),
            Governed::RemoveDamageInCleanup(objects) => {
                format!(
                    "damage isn't removed from {} during cleanup steps",
                    self.objects(objects)
                )
            }
            Governed::CantPhaseIn(Objects::All {
                filter: Filter::Any,
                ..
            }) => "permanents can't phase in".to_owned(),
            Governed::CantPhaseIn(objects) => {
                format!("{} can't phase in", self.objects(objects))
            }
            Governed::CantPhaseOut(objects) => {
                format!("{} can't phase out", self.objects(objects))
            }
            Governed::CantUntap(objects) => {
                format!("{} can't become untapped", self.objects(objects))
            }
            Governed::RemoveCounters { on, kind } => {
                format!(
                    "{} counters can't be removed from {}",
                    kind.name(),
                    self.objects(on)
                )
            }
            Governed::BeSacrificed(objects) => super::steps::cant_be_sacrificed(self, objects),
            what if what.is_about_what_the_target_damages() => {
                "if the creature deals damage to a creature this turn, the creature dealt \
                        damage can't be regenerated"
                    .to_owned()
            }
            // "Creatures dealt damage by this creature this turn can't be regenerated this turn."
            Governed::Regenerate(objects @ Objects::All { filter, .. })
                if filter.reads_damaged_by() =>
            {
                format!("{} can't be regenerated this turn", self.group(objects))
            }
            Governed::Regenerate(objects) => {
                format!("{} can't be regenerated", self.objects(objects))
            }
            Governed::PreventOrRedirectDamageTo(objects) => format!(
                "damage that would be dealt to {} this turn can't be prevented or dealt instead to \
                 another permanent or player",
                self.objects(objects)
            ),
            Governed::BecomeSuspected(objects) => {
                format!("{} can't become suspected", self.objects(objects))
            }
            Governed::Crew(objects) => self.cant_crew(objects),
            Governed::Transform(objects) => self.cant_transform(objects),
            // Umbra armor alone is the keyword, which `static_clauses` words with a condition.
            Governed::UmbraArmor(_) => "umbra armor".to_owned(),
            Governed::UntapOnlyChosenType(types) => self.untaps_one_type(rule, types),
            Governed::UntapAtMost { permanents, limit } => {
                self.untap_at_most(rule.players, who.to_owned(), permanents, limit)
            }
            // "Permanents your opponents control can't be turned face up."
            Governed::TurnFaceUp(objects @ Objects::All { .. }) => {
                format!("{} can't be turned face up", self.group(objects))
            }
            // The permanent can be turned face up only while it is face down.
            Governed::TurnFaceUp(objects) => {
                format!(
                    "as long as {} is face down, it can't be turned face up",
                    self.objects(objects)
                )
            }
            // "Ward abilities of creatures your opponents control don't trigger."
            Governed::TriggerWard(objects) => {
                format!("ward abilities of {} don't trigger", self.group(objects))
            }
            Governed::LegendRule(objects) => {
                let objects = self.group(objects);
                format!("the \"legend rule\" doesn't apply to {objects}")
            }
            Governed::StationsWith { creatures, by } => self.stationing(creatures, by),
            Governed::StationsWithPowerTimes { creatures, factor } => {
                self.stationing_times(creatures, factor)
            }
            Governed::CrewsWith { creatures, by } => self.crewing(creatures, by),
            _ => unreachable!("a rule of another group"),
        }
    }
}

//! The recipients a total of damage is divided among: "divided as you choose among one or two
//! targets", "any number of target creatures".

use super::Kind;
use crate::effect::DividedTotal;
use crate::filter::Filter;
use crate::render::Ctx;
use crate::render::words::list;
use crate::target::{TargetKind, TargetSpec};

impl Ctx {
    /// The recipients after "divided as you choose among" or "distribute ... among".
    pub(in crate::render) fn divided_recipients(
        &mut self,
        index: crate::SpecIx,
        total: DividedTotal,
    ) -> String {
        let Some(&spec) = self.targets.get(index.index()) else {
            return "targets".to_owned();
        };
        if let Some(mentioned) = self.mentioned.get_mut(index.index()) {
            *mentioned = true;
        }
        let total = match total {
            DividedTotal::Fixed(n) => n,
            DividedTotal::X => u8::MAX,
        };
        self.divided_recipients_spec(spec, total, true)
    }

    /// "Distribute two +1/+1 counters among one or two target creatures".
    pub(in crate::render) fn distribute_counters(
        &mut self,
        kind: crate::CounterKind,
        spec: crate::SpecIx,
        total: DividedTotal,
    ) -> Vec<String> {
        let name = kind.name();
        let amount = match total {
            DividedTotal::Fixed(n) => crate::Amount::Fixed(n),
            DividedTotal::X => crate::Amount::X,
        };
        let counters = self.count_of(
            amount,
            &format!("{name} counter"),
            &format!("{name} counters"),
        );
        let recipients = self.divided_recipients(spec, total);
        let rest = format!("{counters} among {recipients}");
        vec![
            self.clause(crate::Players::You, ("distribute", "distributes"), |_| {
                rest.clone()
            }),
        ]
    }

    /// "Move a +1/+1 counter from this creature onto that creature".
    pub(in crate::render) fn move_counter(
        &mut self,
        kind: crate::CounterKind,
        from: crate::Objects,
        to: crate::Objects,
    ) -> Vec<String> {
        let rest = format!(
            "{} counter from {} onto {}",
            crate::render::words::with_article(kind.name()),
            self.objects(from),
            self.objects(to)
        );
        vec![self.clause(crate::Players::You, ("move", "moves"), |_| rest.clone())]
    }

    /// "Put its counters on target creature you control".
    pub(in crate::render) fn put_counters_of(
        &mut self,
        from: crate::Objects,
        to: crate::Objects,
    ) -> Vec<String> {
        // The object an ability has just spoken of, its own or the one it triggered on, is "it".
        let whose = if matches!(from, crate::Objects::This | crate::Objects::TriggeredOn) {
            "its".to_owned()
        } else {
            format!("{}'s", self.objects(from))
        };
        let rest = format!("{whose} counters on {}", self.objects(to));
        vec![self.clause(crate::Players::You, ("put", "puts"), |_| rest.clone())]
    }

    /// "Remove all counters from it".
    pub(in crate::render) fn remove_all_counters(
        &mut self,
        objects: crate::Objects,
    ) -> Vec<String> {
        let from = format!("all counters from {}", self.objects(objects));
        vec![self.clause(crate::Players::You, ("remove", "removes"), |_| from.clone())]
    }

    /// "Double the number of +1/+1 counters on each creature you control", or with no kind
    /// "double the number of each kind of counter on each creature you control".
    pub(in crate::render) fn double_counters(
        &mut self,
        objects: crate::Objects,
        kind: Option<crate::CounterKind>,
    ) -> Vec<String> {
        let target = self.each_of(objects);
        let on = match kind {
            Some(kind) => format!("the number of {} counters on {target}", kind.name()),
            None => format!("the number of each kind of counter on {target}"),
        };
        vec![self.clause(crate::Players::You, ("double", "doubles"), |_| on.clone())]
    }

    pub(in crate::render) fn divided_recipients_spec(
        &mut self,
        spec: TargetSpec,
        total: u8,
        with_target: bool,
    ) -> String {
        if spec.kind == TargetKind::PermanentOrPlayer {
            return match (spec.required() == 0, total) {
                (true, 1) => "up to one target",
                (false, 1) => "one target",
                (false, 2) => "one or two targets",
                _ => "any number of targets",
            }
            .to_owned();
        }
        let target_word = if with_target { "target " } else { "" };
        let kind = if spec.kind == TargetKind::Player {
            Kind::Player
        } else {
            Kind::Permanent
        };
        let noun = self.noun(spec.filter, kind);
        let other = if spec.other || spec.distinct {
            "other "
        } else {
            ""
        };
        // A prompt for "up to that many target creatures" names the number its ability
        // carries in figures: "up to 2 creatures".
        if spec.up_to_carried && !with_target && total > 1 {
            return format!("up to {total} {other}{}", noun.plural(kind));
        }
        if total == 1 {
            let count = if spec.required() == 0 {
                "up to one"
            } else {
                "one"
            };
            return format!("{count} {other}{target_word}{}", noun.singular(kind));
        }
        let count = if spec.required() == 0 || total > 2 {
            "any number of"
        } else {
            "one or two"
        };
        let names = if let Filter::AnyOf(filters) = spec.filter {
            let alternatives: Vec<_> = filters
                .iter()
                .map(|&f| self.noun(f, kind).plural(kind))
                .collect();
            list(&alternatives, "and/or")
        } else {
            noun.plural(kind)
        };
        format!("{count} {other}{target_word}{names}")
    }
}

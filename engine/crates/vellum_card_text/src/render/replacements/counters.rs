//! The words of a replacement of how many counters are put on permanents and players.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::number;
use super::Count;
use crate::counter::CounterKind;
use crate::effect::Players;
use crate::filter::Filter;

impl Ctx {
    /// "If an effect would put one or more counters on a permanent you control, it puts twice
    /// that many of those counters on that permanent instead", or without `only_effects`, "If
    /// one or more +1/+1 counters would be put on a creature you control, that many plus one
    /// +1/+1 counters are put on it instead".
    pub(super) fn replaced_counters(
        &mut self,
        objects: &Filter,
        kind: Option<CounterKind>,
        only_effects: bool,
        [by, players]: [Option<Players>; 2],
        count: Count,
    ) -> String {
        let noun = self.noun(*objects, Kind::Permanent);
        let on = noun.indefinite(Kind::Permanent);
        let counters = match kind {
            Some(kind) => format!("{} counters", kind.name()),
            None => "counters".to_owned(),
        };
        let many = match count {
            Count::Multiply(2) => "twice that many".to_owned(),
            Count::Multiply(n) => format!("{} times that many", number(n)),
            Count::Plus(n) => format!("that many plus {}", number(n)),
        };
        if let Some(by) = by {
            return self.counters_put_by(by, objects, players, kind.is_none(), &counters, &many);
        }
        if only_effects {
            let that = noun.that_permanent();
            format!(
                "if an effect would put one or more {counters} on {on}, it puts {many} of those \
                 counters on {that} instead"
            )
        } else {
            let rest = match kind {
                Some(_) => counters.clone(),
                None => "of each of those kinds of counters".to_owned(),
            };
            format!(
                "if one or more {counters} would be put on {on}, {many} {rest} are put on it \
                 instead"
            )
        }
    }
}

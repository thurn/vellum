//! A replacement of the counters a named player puts, on permanents and maybe players.

use super::Ctx;
use super::filters::Kind;
use crate::effect::Players;
use crate::filter::Filter;

impl Ctx {
    /// "If you would put one or more counters on a permanent or player, put twice that many of
    /// each of those kinds of counters on that permanent or player instead"
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
    /// word 'instead' are replacement effects." Or, of permanents alone, "if you would put one or
    /// more +1/+1 counters on a creature you control, put that many plus one +1/+1 counters on it
    /// instead". `counters` names them and `many` says how many.
    pub(super) fn counters_put_by(
        &mut self,
        by: Players,
        objects: &Filter,
        players: Option<Players>,
        every_kind: bool,
        counters: &str,
        many: &str,
    ) -> String {
        let noun = self.noun(*objects, Kind::Permanent);
        let (on, that) = match players {
            Some(_) if matches!(objects, Filter::Any) => (
                "a permanent or player".to_owned(),
                "that permanent or player".to_owned(),
            ),
            // "On a creature or planeswalker you control or on yourself".
            Some(Players::You) => (
                format!("{} or on yourself", noun.indefinite(Kind::Permanent)),
                "that permanent or player".to_owned(),
            ),
            Some(_) => (
                format!("{} or player", noun.indefinite(Kind::Permanent)),
                format!("{} or player", noun.that_permanent()),
            ),
            None => (noun.indefinite(Kind::Permanent), "it".to_owned()),
        };
        let who = if matches!(by, Players::EachOpponent) {
            "an opponent".to_owned()
        } else {
            self.player(by)
        };
        let put = if matches!(by, Players::You) {
            "put"
        } else {
            "they put"
        };
        let rest = if every_kind {
            "of each of those kinds of counters"
        } else {
            counters
        };
        format!(
            "if {who} would put one or more {counters} on {on}, {put} {many} {rest} on {that} \
             instead"
        )
    }
}

//! Removing counters of any kind, or up to a number of them, from permanents and players.

use super::Ctx;
use super::words::with_article;
use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Objects, Players, Recipients};
use vellum_card::CounterEffect;

impl Ctx {
    /// "Remove a +1/+1 counter from this creature", "Remove up to three counters from target
    /// creature" ([`CounterEffect::RemoveCounters`]) and "Remove up to one counter from target opponent"
    /// ([`CounterEffect::RemovePlayerCounters`]). Nothing of any other instruction.
    pub(super) fn remove_counters(&mut self, effect: &Effect) -> Vec<String> {
        if let Effect::Counters(CounterEffect::RemovePlayerCounters {
            player,
            kind,
            count,
            up_to,
        }) = *effect
        {
            // As many as the player has of one kind is all of them (see CR 609.3).
            if let (Some(kind), false, Amount::PlayerCounters(of, counted)) = (kind, up_to, count)
                && (of, counted) == (player, kind)
            {
                let all = |_: &mut Ctx| format!("all {} counters", kind.name());
                return vec![self.stated(player, ("lose", "loses"), all)];
            }
            let from = self.player(player);
            return vec![self.removed_from(kind, count, up_to, &from)];
        }
        let Effect::Counters(CounterEffect::RemoveCounters {
            objects,
            kind,
            count,
            up_to,
        }) = *effect
        else {
            return Vec::new();
        };
        // As many as there are of every kind is every counter of this one (see CR 609.3).
        if let (Some(kind), false, Amount::AllCounters(&of)) = (kind, up_to, count)
            && of == objects
        {
            let from = self.each_of(objects);
            let rest = format!("all {} counters from {from}", kind.name());
            return vec![self.clause(Players::You, ("remove", "removes"), |_| rest.clone())];
        }
        if let (Some(kind), false) = (kind, up_to) {
            return self.counters(objects, kind, count, false);
        }
        let from = self.each_of(objects);
        vec![self.removed_from(kind, count, up_to, &from)]
    }

    /// "Target opponent loses all counters", and of anything else "Remove all counters from
    /// [`from`]" ([`CounterEffect::RemoveAllCountersFrom`]).
    pub(super) fn remove_all_counters_from(&mut self, from: Recipients) -> Vec<String> {
        if let Recipients::Players(players) = from {
            let all = |_: &mut Ctx| "all counters".to_owned();
            return vec![self.stated(players, ("lose", "loses"), all)];
        }
        let rest = format!("all counters from {}", self.recipients(from));
        vec![self.clause(Players::You, ("remove", "removes"), |_| rest.clone())]
    }

    /// "Remove [up to] [count] [kind] counters from [`from`]".
    fn removed_from(
        &mut self,
        kind: Option<CounterKind>,
        count: Amount,
        up_to: bool,
        from: &str,
    ) -> String {
        let name = kind.map_or_else(String::new, |kind| format!("{} ", kind.name()));
        let counters = match (up_to, count) {
            // "up to one counter", not "up to a counter".
            (true, Amount::Fixed(1)) => format!("one {name}counter"),
            _ => self.count_of(count, &format!("{name}counter"), &format!("{name}counters")),
        };
        let up_to = if up_to { "up to " } else { "" };
        let rest = format!("{up_to}{counters} from {from}");
        self.clause(Players::You, ("remove", "removes"), |_| rest.clone())
    }

    /// "You may remove a counter from another target permanent or opponent": the removals from a
    /// permanent and from a player that one target may be, each of up to one counter of any kind,
    /// are one instruction. Of more than one, "remove up to five counters from target artifact,
    /// creature, planeswalker, or opponent".
    pub(super) fn remove_from_either(
        &mut self,
        permanent: &Effect,
        player: &Effect,
    ) -> Option<String> {
        let (
            &Effect::Counters(CounterEffect::RemoveCounters {
                objects: Objects::Target(target),
                kind,
                count: Amount::Fixed(count),
                up_to: true,
            }),
            &Effect::Counters(CounterEffect::RemovePlayerCounters {
                player: Players::Target(same),
                kind: same_kind,
                count: Amount::Fixed(same_count),
                up_to: true,
            }),
        ) = (permanent, player)
        else {
            return None;
        };
        if target != same || kind != same_kind || count != same_count {
            return None;
        }
        if count != 1 {
            let from = self.each_of(Objects::Target(target));
            return Some(self.removed_from(kind, Amount::Fixed(count), true, &from));
        }
        let counter = kind.map_or_else(
            || "a counter".to_owned(),
            |kind| with_article(&format!("{} counter", kind.name())),
        );
        let from = self.each_of(Objects::Target(target));
        self.may = true;
        Some(self.clause(Players::You, ("remove", "removes"), |_| {
            format!("{counter} from {from}")
        }))
    }
}

//! Describing the original and new recipients of redirected damage.

use super::{Ctx, DamageMatch, Duration, Filter, Kind, Objects, Players, Recipients, Rewrite};
use crate::RedirectedAmount;

impl Ctx {
    /// "The next time a source of your choice would deal damage this turn, that damage is dealt to that
    /// source's controller instead" ([`Rewrite::RedirectNextToController`]), or what the card that
    /// began the effect does with the damage ([`Rewrite::AlsoDealtToController`],
    /// [`Rewrite::RemoveCountersInstead`]), or nothing for another rewrite.
    fn damage_of_its_maker(
        &mut self,
        matching: DamageMatch,
        rewrite: Rewrite,
        duration: Duration,
    ) -> Option<String> {
        if let Rewrite::RedirectNextToController {
            choose_source: true,
        } = rewrite
        {
            let source = (self.noun(matching.source, Kind::Source)).indefinite(Kind::Source);
            return Some(format!(
                "the next time {source} of your choice would deal damage this turn, that damage is dealt to that source's controller instead"
            ));
        }
        if rewrite == Rewrite::AlsoDealtToController {
            let source = (self.noun(matching.source, Kind::Source)).indefinite(Kind::Source);
            let whom = (matching.to).map_or_else(String::new, |to| self.recipients(to));
            let this = self.this_word();
            return Some(format!(
                "the next time {source} of your choice would deal damage to {whom} this turn, instead that source deals that much damage to {whom} and {this} deals that much damage to that source's controller"
            ));
        }
        // "For each 1 damage that would be dealt to you until your next upkeep, you remove an echo
        // counter from this enchantment instead."
        if let Rewrite::RemoveCountersInstead(kind) = rewrite {
            let whom = (matching.to).map_or_else(String::new, |to| self.recipients(to));
            let counter = super::super::words::with_article(&format!("{} counter", kind.name()));
            let until = super::super::words::duration_suffix(duration, &self.this);
            let this = self.objects(Objects::This);
            return Some(format!(
                "for each 1 damage that would be dealt to {whom}{until}, you remove {counter} from {this} instead"
            ));
        }
        None
    }

    /// "... to you this turn by target unblocked creature is dealt to its controller instead"
    /// ([`Rewrite::RedirectAllToController`]), or "... to target creature this turn is dealt to
    /// you instead" ([`Rewrite::DealtToPlayer`]).
    pub(super) fn redirected_from_you_or_to_you(
        &mut self,
        matching: DamageMatch,
        rewrite: Rewrite,
    ) -> String {
        if let Rewrite::DealtToPlayer(whom) = rewrite {
            let whom = self.player(whom);
            let clause = self.redirected_damage_to(matching, &whom);
            return clause.replacen(" is dealt to ", " this turn is dealt to ", 1);
        }
        // "All damage that would be dealt this turn by target sorcery spell is dealt to that spell's
        // controller instead."
        if matching.to.is_none() {
            let source = self.damage_sources(matching.source);
            return format!(
                "all damage that would be dealt this turn by {source} is dealt to that spell's \
                 controller instead"
            );
        }
        let clause = self.redirected_damage_to(matching, "its controller");
        clause.replacen(" by ", " this turn by ", 1)
    }

    /// "All damage that would be dealt to you and other permanents you control is dealt to this
    /// creature instead" ([`crate::Rewrite::DealtTo`]).
    pub(in crate::render) fn redirected_damage(
        &mut self,
        matching: DamageMatch,
        instead: Objects,
    ) -> String {
        let instead = self.objects(instead);
        self.redirected_damage_to(matching, &instead)
    }

    /// [`Ctx::redirected_damage`], with whom it is dealt to instead already worded.
    pub(in crate::render) fn redirected_damage_to(
        &mut self,
        matching: DamageMatch,
        instead: &str,
    ) -> String {
        let whom = match matching.to {
            None => "players and permanents".to_owned(),
            Some(Recipients::Players(players) | Recipients::PlayersWho(players, _)) => {
                self.player(players)
            }
            Some(Recipients::Permanents(objects) | Recipients::AttackedBy(objects)) => {
                self.counted_objects(objects)
            }
            Some(Recipients::TargetAndCreatures(spec)) => self.target_and_creatures(spec),
            Some(Recipients::RandomOpponent) => "a random opponent".to_owned(),
            Some(Recipients::Both(players, objects)) => {
                let permanents = self.counted_objects(objects);
                format!("{} and {permanents}", self.player(players))
            }
        };
        let source = if matching.source == Filter::Any {
            String::new()
        } else {
            format!(" by {}", self.damage_sources(matching.source))
        };
        let damage = match matching.combat {
            None => "damage",
            Some(true) => "combat damage",
            Some(false) => "noncombat damage",
        };
        format!("all {damage} that would be dealt to {whom}{source} is dealt to {instead} instead")
    }

    /// "The next 2 damage that a source of your choice would deal to you and/or permanents you
    /// control this turn is dealt to any target instead" ([`Rewrite::RedirectNext`]), or "All
    /// damage that would be dealt this turn to target creature you control by a source of your
    /// choice is dealt to another target creature instead" ([`Rewrite::RedirectAllFrom`]), or
    /// a redirection to the source's controller ([`Rewrite::RedirectNextToController`]), or a multiple
    /// of one creature's next damage ([`Rewrite::MultiplyNext`]), or
    /// "The next time damage would be dealt to target creature this turn, destroy that creature
    /// instead" ([`Rewrite::DestroyInsteadOnce`]), or nothing for another rewrite.
    pub(super) fn redirected_next(
        &mut self,
        matching: DamageMatch,
        rewrite: Rewrite,
        duration: Duration,
    ) -> String {
        if let Rewrite::RedirectAllFrom { to } = rewrite {
            let damage = super::damage_kind(matching.combat);
            let whom = match matching.to {
                Some(from) => self.recipients(from),
                None => "players and permanents".to_owned(),
            };
            let source = (self.noun(matching.source, Kind::Source)).indefinite(Kind::Source);
            let instead = self.objects(to);
            return format!(
                "all {damage} that would be dealt this turn to {whom} by {source} of your choice is dealt to {instead} instead"
            );
        }
        if let Rewrite::RedirectNextEvent { to, choose_source } = rewrite {
            return self.redirected_event(matching, to, choose_source);
        }
        // "The next time an instant or sorcery spell would deal damage to you this turn, that spell
        // deals that damage to its controller instead."
        if let Some(clause) = self.damage_of_its_maker(matching, rewrite, duration) {
            return clause;
        }
        if let Rewrite::RedirectNextToController { .. } = rewrite {
            let source = (self.noun(matching.source, Kind::Spell)).indefinite(Kind::Spell);
            let whom = matching
                .to
                .map_or_else(String::new, |to| self.recipients(to));
            return format!(
                "the next time {source} would deal damage to {whom} this turn, that spell deals that damage to its controller instead"
            );
        }
        // "The next time that creature would deal combat damage this turn, it deals double that
        // damage instead."
        if let Rewrite::MultiplyNext { times, by } = rewrite {
            let damage = super::damage_kind(matching.combat);
            let creature = if by == Objects::Those {
                "that source".to_owned()
            } else {
                self.objects(by)
            };
            let much = match times {
                2 => "double".to_owned(),
                3 => "triple".to_owned(),
                n => format!("{n} times"),
            };
            return format!(
                "the next time {creature} would deal {damage} this turn, it deals {much} that damage instead"
            );
        }
        if rewrite == Rewrite::DestroyInsteadOnce {
            let damage = super::damage_kind(matching.combat);
            let whom = (matching.to).map_or_else(String::new, |to| self.recipients(to));
            return format!(
                "the next time {damage} would be dealt to {whom} this turn, destroy that creature instead"
            );
        }
        let Rewrite::RedirectNext {
            amount,
            to,
            choose_source,
        } = rewrite
        else {
            return String::new();
        };
        let damage = super::damage_kind(matching.combat);
        let whom = match matching.to {
            // One target of either kind: "target creature, planeswalker, or player".
            Some(to @ Recipients::Both(Players::Target(a), Objects::Target(b))) if a == b => {
                self.recipients(to)
            }
            Some(Recipients::Both(players, objects)) => {
                let permanents = self.counted_objects(objects);
                format!("{} and/or {permanents}", self.player(players))
            }
            Some(to) => self.recipients(to),
            None => "players and/or permanents".to_owned(),
        };
        let dealt = if choose_source {
            let source = (self.noun(matching.source, Kind::Source)).indefinite(Kind::Source);
            format!("that {source} of your choice would deal to {whom}")
        } else {
            format!("that would be dealt to {whom}")
        };
        let instead = self.recipients(to);
        let clause = if duration == Duration::EndOfTurn {
            format!("{dealt} this turn")
        } else {
            dealt
        };
        let prefix = if duration == Duration::EndOfTurn {
            String::new()
        } else {
            self.duration_prefix(duration)
        };
        let amount = match amount {
            RedirectedAmount::Fixed(n) => n.to_string(),
            RedirectedAmount::Of(amount) => self.amount(*amount),
        };
        format!("{prefix}the next {amount} {damage} {clause} is dealt to {instead} instead")
    }

    /// "The next time a creature of the chosen type would deal damage to you this turn, prevent that
    /// damage" ([`crate::Prevention::NextTimeFromSources`]).
    pub(super) fn prevented_next_time_by(
        &mut self,
        from: Filter,
        subject: &str,
        damage: &str,
    ) -> String {
        let by = if let Filter::OneOf(Objects::This) = from {
            self.this.clone()
        } else {
            self.noun(from, Kind::Permanent).indefinite(Kind::Permanent)
        };
        format!(
            "the next time {by} would deal {damage} to {subject} this turn, prevent that damage"
        )
    }

    /// "The next time a source of your choice would deal damage to you this turn, that damage is dealt
    /// to this creature instead" ([`Rewrite::RedirectNextEvent`]).
    fn redirected_event(
        &mut self,
        matching: DamageMatch,
        to: Recipients,
        choose_source: bool,
    ) -> String {
        let damage = super::damage_kind(matching.combat);
        // "The next time target attacking creature would deal combat damage to this creature this
        // turn, that creature deals that damage to itself instead": the target is named first.
        if let (Filter::OneOf(&dealer @ Objects::Target(a)), Some(whom)) =
            (matching.source, matching.to)
            && to == Recipients::Permanents(Objects::Target(a))
        {
            let dealer = self.objects(dealer);
            let whom = self.recipients(whom);
            return format!(
                "the next time {dealer} would deal {damage} to {whom} this turn, that creature deals that damage to itself instead"
            );
        }
        let instead = self.recipients(to);
        match matching.to {
            None if choose_source => {
                let source = (self.noun(matching.source, Kind::Source)).indefinite(Kind::Source);
                format!(
                    "the next time {source} of your choice would deal {damage} this turn, that damage is dealt to {instead} instead"
                )
            }
            // "The next time it would deal combat damage this turn, it deals that damage to you".
            None => {
                let this = self.objects(Objects::This);
                format!(
                    "the next time {this} would deal {damage} this turn, it deals that damage to {instead} instead"
                )
            }
            // "The next time this creature would deal combat damage to an opponent this turn".
            Some(Recipients::Players(Players::EachOpponent)) => {
                let this = self.objects(Objects::This);
                format!(
                    "the next time {this} would deal {damage} to an opponent this turn, it deals that damage to {instead} instead"
                )
            }
            Some(Recipients::Both(players, objects)) => {
                let permanent = self.objects(objects);
                format!(
                    "the next time {damage} would be dealt to {permanent} and/or {} this turn, that damage is dealt to {instead} instead",
                    self.player(players)
                )
            }
            Some(whom @ Recipients::Permanents(Objects::Target(_))) if choose_source => {
                let whom = self.recipients(whom);
                let source = (self.noun(matching.source, Kind::Source)).indefinite(Kind::Source);
                format!(
                    "the next time {source} of your choice would deal {damage} to {whom} this turn, that source deals that damage to {instead} instead"
                )
            }
            // "The next time damage would be dealt to this creature this turn", from any source.
            Some(whom @ Recipients::Permanents(Objects::This))
                if !choose_source && matching.source == crate::Filter::Any =>
            {
                let whom = self.recipients(whom);
                format!(
                    "the next time {damage} would be dealt to {whom} this turn, that damage is dealt to {instead} instead"
                )
            }
            Some(whom) => {
                let whom = self.recipients(whom);
                let source = (self.noun(matching.source, Kind::Source)).indefinite(Kind::Source);
                let chosen = if choose_source { " of your choice" } else { "" };
                format!(
                    "the next time {source}{chosen} would deal {damage} to {whom} this turn, that damage is dealt to {instead} instead"
                )
            }
        }
    }

    /// The clause of a static prevention of all damage to players
    /// ([`crate::Replaced::DamageTo`]): "prevent all damage that would be dealt to you".
    pub(in crate::render) fn prevented_to(&mut self, players: Players) -> String {
        format!(
            "prevent all damage that would be dealt to {}",
            self.player(players)
        )
    }
}

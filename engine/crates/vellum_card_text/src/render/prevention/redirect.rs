//! Describing the original and new recipients of redirected damage.

use super::{Ctx, DamageMatch, Duration, Filter, Kind, Objects, Players, Recipients, Rewrite};

impl Ctx {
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
    pub(super) fn redirected_damage_to(&mut self, matching: DamageMatch, instead: &str) -> String {
        let whom = match matching.to {
            None => "players and permanents".to_owned(),
            Some(Recipients::Players(players) | Recipients::PlayersWho(players, _)) => {
                self.player(players)
            }
            Some(Recipients::Permanents(objects) | Recipients::AttackedBy(objects)) => {
                self.counted_objects(objects)
            }
            Some(Recipients::TargetAndCreatures(spec)) => self.target_and_creatures(spec),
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
    /// nothing for another rewrite.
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
        let by = self.noun(from, Kind::Permanent).indefinite(Kind::Permanent);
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
        let instead = self.recipients(to);
        match matching.to {
            // "The next time it would deal combat damage this turn, it deals that damage to you".
            None => {
                let this = self.objects(Objects::This);
                format!(
                    "the next time {this} would deal {damage} this turn, it deals that damage to {instead} instead"
                )
            }
            Some(Recipients::Both(players, objects)) => {
                let permanent = self.objects(objects);
                format!(
                    "the next time {damage} would be dealt to {permanent} and/or {} this turn, that damage is dealt to {instead} instead",
                    self.player(players)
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

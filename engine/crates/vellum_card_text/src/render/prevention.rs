//! How instructions deal, prevent, or replace damage: "prevent the next 4 damage that
//! would be dealt to any target this turn", "the next time a red source of your choice would
//! deal damage to you this turn, prevent that damage".

pub(super) use self::partly::source_controller_draws;
pub(super) use self::recipient::prevented_for_a_counter;
use super::Ctx;
use super::another::another;
use super::filters::Kind;
use super::words::{list, number};
use crate::Zone;
use crate::ability::Ability;
use crate::characteristics::Types;
use crate::continuous::{DamageMatch, Duration, Replaced, Replacement, Rewrite, SourceBound};
use crate::effect::{Amount, Objects, Players, PreventSide, Prevention, Recipients};
use crate::filter::Filter;
use crate::trigger::TriggerEvent;

mod from_sources;
mod milled;
mod partly;
mod recipient;
mod redirect;
mod rider;
mod shielded;
mod this_turn;

impl Ctx {
    /// "This deals X damage to target creature, where X is ... Excess damage is dealt to that
    /// creature's controller instead."
    pub(super) fn deal_excess_damage(&mut self, to: Recipients, amount: Amount) -> Vec<String> {
        self.this_named.set(true);
        let to = if let Recipients::Permanents(objects) = to {
            self.each_of(objects)
        } else {
            self.recipients(to)
        };
        let dealt = if let Amount::Fixed(n) = amount {
            format!("{} deals {n} damage to {to}", self.this_word())
        } else {
            let x = self.amount(amount);
            format!(
                "{} deals X damage to {to}, where X is {x}",
                self.this_word()
            )
        };
        vec![
            dealt,
            "excess damage is dealt to that creature's controller instead".to_owned(),
        ]
    }

    /// "This creature deals 3 damage to any target", or "deals 2 damage divided as you choose
    /// among one or two targets".
    pub(super) fn deal_damage(&mut self, to: Recipients, amount: Amount) -> Vec<String> {
        // The object is the source, so an amount read from it is read from "it".
        self.this_named.set(true);
        self.dealt_damage_this_way = true;
        if let Amount::Divided { spec, total } = amount {
            return vec![self.divided_damage(spec, total)];
        }
        if let Amount::DividedEvenly { spec, total } = amount {
            let damage = self.amount(amount);
            let recipients = self.divided_recipients(spec, total);
            return vec![format!(
                "{} deals {damage} damage divided evenly, rounded down, among {recipients}",
                self.this_word()
            )];
        }
        if let Amount::Times(n, &Amount::Count(&Objects::Carried)) = amount
            && self.carries_exiled()
        {
            let to = self.recipients(to);
            return vec![format!(
                "{} deals {n} damage to {to} for each of those cards that are still exiled",
                self.this_word()
            )];
        }
        if let Amount::Count(objects) = amount
            && !self.where_x
            && to == Recipients::Players(Players::DefendingPlayer)
        {
            let count = self.counted_objects(*objects).replacen(
                "defending player controls",
                "they control",
                1,
            );
            return vec![format!(
                "{} deals damage to defending player equal to the number of {count}",
                self.this_word()
            )];
        }
        if let Some(clause) = self.damage_to_target_player_first(to, amount) {
            return vec![clause];
        }
        let damage = if let Amount::Count(objects) = amount
            && !self.where_x
        {
            format!("damage equal to the number of {}", self.tallied(*objects))
        } else if let Amount::Times(n @ 3.., Amount::Count(objects @ Objects::Paid(_))) = amount {
            // "Damage equal to three times the number of creatures tapped this way".
            let times = number(n);
            let counted = self.tallied(**objects);
            format!("damage equal to {times} times the number of {counted}")
        } else {
            self.quantity(amount, "damage")
        };
        // "2 damage to target creature and 2 damage to that creature's controller".
        if let Recipients::Both(Players::ControllerOf(whose), objects @ Objects::Target(n)) = to
            && whose == objects
            && let Some(spec) = self.targets.get(n.index()).filter(|spec| !spec.several())
        {
            let noun = self.noun(super::conditions::kind_of(spec.filter), Kind::Permanent);
            return vec![format!(
                "{} deals {damage} to {} and {damage} to that {}'s controller",
                self.this_word(),
                self.objects(objects),
                noun.singular(Kind::Permanent)
            )];
        }
        // Vengeful Tracker's "whenever an opponent sacrifices an artifact, this creature
        // deals 2 damage to them": who controlled it is who sacrificed it (see CR 701.21a).
        let sacrificer = to == Recipients::Players(Players::ControllerOf(Objects::TriggeredOn))
            && self
                .trigger
                .is_some_and(|trigger| trigger.event == TriggerEvent::Sacrifices);
        let to = if sacrificer {
            "them".to_owned()
        } else if let Recipients::Permanents(objects @ (Objects::All { .. } | Objects::Target(_))) =
            to
        {
            self.each_of(objects)
        } else if let Recipients::Both(Players::Target(a), Objects::Target(b)) = to
            && a == b
        {
            // "Deals 2 damage to each of two targets".
            self.each_of(Objects::Target(b))
        } else if to == Recipients::Permanents(Objects::This) {
            // The object deals the damage, so it is dealt to "itself", as Stuffy Doll's
            // "{T}: This creature deals 1 damage to itself."
            "itself".to_owned()
        } else if let Recipients::Permanents(Objects::InZoneOf {
            zone: zone @ Zone::Battlefield,
            players: Players::ThatPlayer,
            filter,
        }) = to
        {
            // "Each creature and planeswalker that player controls".
            let kind = Kind::of_zone(zone);
            let each = self.noun(filter, kind).each_one(kind);
            format!("each {each} that player controls")
        } else {
            self.recipients(to)
        };
        // "Deals damage to target creature equal to the number of Mountains you control".
        if self.recipient_first
            && let Some(measure) = damage.strip_prefix("damage equal to ")
        {
            return vec![format!(
                "{} deals damage to {to} equal to {measure}",
                self.this_word()
            )];
        }
        vec![format!("{} deals {damage} to {to}", self.this_word())]
    }

    /// "Deals damage to target player equal to the number of cards in that player's hand":
    /// the player is named where it is dealt the damage, before the count reads it.
    fn damage_to_target_player_first(&mut self, to: Recipients, amount: Amount) -> Option<String> {
        let (Amount::Count(objects), Recipients::Players(Players::Target(_))) = (amount, to) else {
            return None;
        };
        if !self.recipient_first || self.where_x {
            return None;
        }
        let to = self.recipients(to);
        Some(format!(
            "{} deals damage to {to} equal to the number of {}",
            self.this_word(),
            self.tallied(*objects)
        ))
    }

    /// The clause of an [`crate::Effect::DealDamageSplit`]: "This deals 5 damage to target
    /// creature and X damage to that creature's controller, where X is the number of Equipment
    /// you control", "target creature you control deals X damage to any other target and X
    /// damage to itself, where X is its power".
    pub(super) fn split_damage(
        &mut self,
        from: Objects,
        parts: &[(Recipients, Amount)],
    ) -> Vec<String> {
        self.dealt_damage_this_way = true;
        let source = if from == Objects::This {
            self.this_word()
        } else {
            self.objects(from)
        };
        // "It deals damage to each player equal to the number of nonbasic lands that player
        // controls": who is dealt it comes before the amount that reads each of them.
        if let [(Recipients::Players(players), amount)] = *parts
            && !matches!(amount, Amount::Fixed(_) | Amount::X)
        {
            let (to, amount) = (self.player(players), self.amount(amount));
            return vec![format!("{source} deals damage to {to} equal to {amount}")];
        }
        let mut x = None;
        let mut dealt = Vec::new();
        for &(to, amount) in parts {
            // "3 damage to each of up to two other targets": several targets each take it.
            let each = if let Recipients::Permanents(Objects::Target(n))
            | Recipients::Both(_, Objects::Target(n)) = to
                && self.target_is_plural(n)
            {
                "each of "
            } else {
                ""
            };
            let to = match to {
                Recipients::Permanents(objects) if objects == from => "itself".to_owned(),
                Recipients::Permanents(objects @ Objects::All { .. }) => self.each_of(objects),
                Recipients::Players(Players::ControllerOf(Objects::Target(n)))
                    if let Some(spec) =
                        self.targets.get(n.index()).filter(|spec| !spec.several()) =>
                {
                    let noun = self.noun(super::conditions::kind_of(spec.filter), Kind::Permanent);
                    format!("that {}'s controller", noun.singular(Kind::Permanent))
                }
                Recipients::Players(_)
                | Recipients::Permanents(_)
                | Recipients::Both(..)
                | Recipients::AttackedBy(_)
                | Recipients::PlayersWho(..)
                | Recipients::RandomOpponent
                | Recipients::TargetAndCreatures(_) => self.recipients(to),
            };
            let damage =
                if let Amount::Fixed(_) | Amount::X | Amount::Difference(_, &Amount::X) = amount {
                    self.quantity(amount, "damage")
                } else {
                    x = Some(if amount == Amount::Power(from) {
                        "its power".to_owned()
                    } else {
                        self.amount(amount)
                    });
                    "X damage".to_owned()
                };
            dealt.push(format!("{damage} to {each}{to}"));
        }
        let x = x.map_or_else(String::new, |x| format!(", where X is {x}"));
        vec![format!("{source} deals {}{x}", list(&dealt, "and"))]
    }

    /// Who is dealt damage: "you", "target creature", "any target".
    pub(super) fn recipients(&mut self, to: Recipients) -> String {
        match to {
            Recipients::Players(players) => self.player(players),
            // "Each creature target player controls".
            Recipients::Permanents(Objects::InZoneOf {
                zone: Zone::Battlefield,
                players: &who @ Players::Target(_),
                filter,
            }) => {
                let kind = Kind::Permanent;
                let one = self.noun(filter, kind).singular(kind);
                format!("each {one} {} controls", self.player(who))
            }
            Recipients::Permanents(objects) => self.objects(objects),
            Recipients::AttackedBy(attacker) => self.attacked_by(attacker),
            Recipients::TargetAndCreatures(spec) => self.target_and_creatures(spec),
            Recipients::RandomOpponent => "a random opponent".to_owned(),
            // "Any target": the one target, said once.
            Recipients::Both(Players::Target(a), Objects::Target(b)) if a == b => {
                self.objects(Objects::Target(b))
            }
            Recipients::Both(Players::ThatPlayer, Objects::Carried) => {
                "that player or planeswalker".to_owned()
            }
            Recipients::Both(
                Players::EachOpponent,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(parts),
                },
            ) if parts.len() == 2
                && parts.contains(&Filter::Types(Types::PLANESWALKER))
                && parts.contains(&Filter::Whose(&Players::EachOpponent)) =>
            {
                "each opponent and each planeswalker they control".to_owned()
            }
            Recipients::Both(
                players,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter:
                        Filter::All(
                            [
                                Filter::Types(Types::CREATURE),
                                Filter::Not(Filter::OneOf(Objects::Carried | Objects::Target(_))),
                            ],
                        ),
                },
            ) => format!("each other creature and {}", self.player(players)),
            Recipients::Both(players, objects) => {
                // "Each creature and each player".
                format!("{} and {}", self.each_of(objects), self.player(players))
            }
            Recipients::PlayersWho(players, condition) => {
                let (one, _) = self.players_who(players, *condition);
                format!("each {one}")
            }
        }
    }

    /// "Prevent all damage that would be dealt to you and creatures you control this turn by
    /// creatures": no source is chosen. `subject` is the recipients' words where they are one
    /// player or some permanents.
    fn prevention_by_all(
        &mut self,
        to: Recipients,
        subject: String,
        from: Option<&'static Filter>,
        damage: &str,
    ) -> String {
        let to = if let Recipients::Both(players, Objects::All { filter, .. }) = to {
            let covered = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            format!("{} and {covered}", self.player(players))
        } else {
            subject
        };
        let by = from.map_or_else(String::new, |from| {
            let by = self.noun(*from, Kind::Permanent).plural(Kind::Permanent);
            format!(" by {by}")
        });
        format!("prevent all {damage} that would be dealt to {to} this turn{by}")
    }

    /// ", where X is your devotion to white", or nothing of the X that was announced.
    fn where_x_is(&mut self, amount: Amount) -> String {
        if amount == Amount::X {
            return String::new();
        }
        format!(", where X is {}", self.amount(amount))
    }

    /// The clause of an [`crate::Effect::PreventDamage`].
    pub(super) fn prevention(
        &mut self,
        to: Recipients,
        prevention: Prevention,
        from: Option<&'static Filter>,
        side: PreventSide,
        combat_only: bool,
    ) -> String {
        if prevention == Prevention::AllFromOthersToYouAndYours {
            return "prevent all damage that would be dealt to you and permanents you control this turn by sources you don't control".to_owned();
        }
        if let Prevention::NextAmount(&crate::effect::Amount::Divided { spec, total }) = prevention
        {
            return self.divided_prevention(spec, total, combat_only);
        }
        let subject = self.shielded(to, prevention);
        let whom = if to.are_everything() {
            String::new()
        } else {
            format!(" to {subject}")
        };
        let damage = if combat_only {
            "combat damage"
        } else {
            "damage"
        };
        if let Prevention::AllFrom(source) = prevention {
            return format!(
                "prevent all {damage} that would be dealt to {subject} by {} this turn",
                self.objects(source)
            );
        }
        if prevention == Prevention::AllFromSources {
            return self.prevention_by_all(to, subject, from, damage);
        }
        if let (Prevention::NextTimeFromSources, Some(from)) = (prevention, from) {
            return self.prevented_next_time_by(*from, &subject, damage);
        }
        if prevention == Prevention::AllFromAnySource {
            return self.prevention_from_sources(to, subject, from, damage);
        }
        let dealt = match side {
            PreventSide::To => "dealt to",
            PreventSide::By => "dealt by",
            PreventSide::ToAndBy => "dealt to and dealt by",
            PreventSide::ByToPlayers => "dealt to players by",
        };
        let source = from.map(|filter| {
            let noun = self.noun(*filter, Kind::Source).indefinite(Kind::Source);
            format!("{noun} of your choice")
        });
        // Damage to everything is damage prevented whoever it would be dealt to, which Oracle
        // text leaves unsaid: "prevent all combat damage that would be dealt this turn".
        let everything = side == PreventSide::To && to.are_everything();
        if side == PreventSide::By
            && source.is_none()
            && prevention == Prevention::All
            && let Some(clause) = this_turn::duration_before_dealer(to, &subject, damage)
        {
            return clause;
        }
        // "Prevent all damage a source of your choice would deal this turn", to anything.
        if everything
            && prevention == Prevention::All
            && let Some(source) = &source
        {
            return format!("prevent all {damage} {source} would deal this turn");
        }
        // "Prevent all damage that would be dealt to you this turn by a source of your choice",
        // and "prevent the next 3 damage that would be dealt to any target this turn by ...".
        if let Prevention::All | Prevention::Next(_) = prevention
            && side == PreventSide::To
            && !to.is_you_and_yours()
            && let Some(source) = &source
        {
            let most = match prevention {
                Prevention::Next(n) => format!("the next {n}"),
                _ => "all".to_owned(),
            };
            return format!(
                "prevent {most} {damage} that would be dealt to {subject} this turn by {source}"
            );
        }
        let event = match (side, source.as_deref()) {
            (_, None) if everything => "would be dealt".to_owned(),
            (PreventSide::To, Some(source)) => {
                format!("{source} would deal to {subject}")
            }
            (_, Some(source)) => format!("would be {dealt} {subject} from {source}"),
            (_, None) => format!("would be {dealt} {subject}"),
        };
        self.prevention_with_duration(
            prevention,
            side,
            damage,
            (&subject, &whom),
            &event,
            source.as_deref(),
        )
    }

    /// Finishes a prevention clause with its amount and duration wording.
    fn prevention_with_duration(
        &mut self,
        prevention: Prevention,
        side: PreventSide,
        damage: &str,
        (subject, whom): (&str, &str),
        event: &str,
        source: Option<&str>,
    ) -> String {
        match prevention {
            Prevention::All
            | Prevention::AllFrom(_)
            | Prevention::AllFromSources
            | Prevention::AllFromAnySource
            | Prevention::AllThen(_)
            | Prevention::AllFromOthersToYouAndYours => {
                format!("prevent all {damage} that {event} this turn")
            }
            // "Until your next turn, prevent all damage target permanent would deal."
            Prevention::AllUntilYourNextTurn if side == PreventSide::By && source.is_none() => {
                format!("until your next turn, prevent all {damage} {subject} would deal")
            }
            Prevention::AllUntilYourNextTurn => {
                format!("until your next turn, prevent all {damage} that {event}")
            }
            Prevention::AllWhileSourceRemains => {
                let lasting = super::words::source_bound(SourceBound::REMAINS, &self.this);
                format!("prevent all {damage} that {event} {lasting}")
            }
            Prevention::Next(n) | Prevention::NextAndGainLife(n) => {
                format!("prevent the next {n} {damage} that {event} this turn")
            }
            Prevention::NextAmount(amount) => {
                let x = self.where_x_is(*amount);
                format!("prevent the next X {damage} that {event} this turn{x}")
            }
            Prevention::NextTime | Prevention::NextTimeDealtBack if side == PreventSide::To => {
                let source = source.unwrap_or("a source");
                format!(
                    "the next time {source} would deal {damage}{whom} this turn, prevent that \
                     damage"
                )
            }
            // "The next time target creature would deal damage this turn, prevent that damage."
            Prevention::NextTime if side == PreventSide::By && source.is_none() => {
                format!(
                    "the next time {subject} would deal {damage} this turn, prevent that damage"
                )
            }
            // "The next time target creature would deal combat damage to one or more players this
            // combat, prevent that damage".
            Prevention::NextTimeThisCombat if side == PreventSide::ByToPlayers => format!(
                "the next time {subject} would deal {damage} to one or more players this combat, \
                 prevent that damage"
            ),
            Prevention::NextTimeThisCombat => {
                format!("the next time {damage} {event} this combat, prevent that damage")
            }
            Prevention::NextTime if side == PreventSide::By => {
                format!(
                    "the next time {subject} would deal {damage} this turn, prevent that damage"
                )
            }
            Prevention::NextTime
            | Prevention::NextTimeDealtBack
            | Prevention::NextTimeFromSources => {
                format!("the next time {damage} {event} this turn, prevent that damage")
            }
        }
    }
}

impl Ctx {
    /// The clause of a static prevention of the damage that `matching` matches
    /// ([`crate::Replaced::Damage`]): "prevent all combat damage that would be dealt to this
    /// creature".
    pub(super) fn prevented(&mut self, matching: DamageMatch) -> String {
        let damage = damage_kind(matching.combat);
        // "Prevent all combat damage that would be dealt by this creature."
        if matching.to.is_none()
            && let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = matching.source
        {
            return format!(
                "prevent all {damage} that would be dealt by {}",
                self.one_damaged(*one)
            );
        }
        let to = match matching.to {
            None => "a permanent or player".to_owned(),
            // "Prevent all damage that would be dealt to creatures you control."
            Some(crate::Recipients::Permanents(Objects::All { filter, .. })) => {
                self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
            }
            Some(to) => self.one_recipient(to),
        };
        // "Prevent all damage that this creature would deal to snow creatures."
        if matching.to.is_some()
            && let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = matching.source
        {
            let dealer = self.one_damaged(*one);
            return format!("prevent all {damage} that {dealer} would deal to {to}");
        }
        let by = if matching.source == Filter::Any {
            String::new()
        } else {
            let source = self.damage_sources(matching.source);
            // "By creatures it's blocking".
            let source = source.replacen("blocked by it", "it's blocking", 1);
            format!(" by {source}")
        };
        format!("prevent all {damage} that would be dealt to {to}{by}")
    }

    /// "Prevent all combat damage that would be dealt to and dealt by this creature": the
    /// prevention of the damage dealt to an object and, in the same paragraph after it, that of
    /// the damage the object deals.
    pub(super) fn prevented_to_and_by(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let prevented = |ability: &Ability| match ability.replacement() {
            Some(&Replacement {
                replaces: Replaced::Damage(matching),
                rewrite: Rewrite::PreventAll,
            }) if ability.condition().is_none() => Some(*matching),
            _ => None,
        };
        let (to, by) = (prevented(before)?, prevented(ability)?);
        let combat = to.combat;
        let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = by.source else {
            return None;
        };
        let dealt_to = DamageMatch {
            to: Some(Recipients::Permanents(*one)),
            combat,
            ..DamageMatch::ANY
        };
        let dealt_by = DamageMatch {
            source: by.source,
            combat,
            ..DamageMatch::ANY
        };
        (to == dealt_to && by == dealt_by).then(|| {
            super::abilities::sentences(&[format!(
                "prevent all {} that would be dealt to and dealt by {}",
                damage_kind(combat),
                self.one_damaged(*one)
            )])
        })
    }

    /// "This creature", "enchanted creature" or "equipped creature", of damage to or by one.
    pub(super) fn one_damaged(&mut self, one: Objects) -> String {
        if one == Objects::This {
            self.this_word()
        } else {
            self.objects(one)
        }
    }

    /// The clause of an [`crate::Effect::ReplaceUntil`]: "if a card would be put into your
    /// graveyard from anywhere this turn, exile it instead", or "until end of turn, if you would
    /// put one or more +1/+1 counters on a creature you control, put that many plus one +1/+1
    /// counters on it instead", or of tokens created ([`super::replacements::lasting_tokens`]), or "until your next turn,
    /// each creature you control enters with an additional +1/+1 counter on it".
    pub(super) fn lasting_replacement(
        &mut self,
        replacement: &Replacement,
        duration: Duration,
    ) -> String {
        if let Replaced::NextEnter(objects) = replacement.replaces {
            return self.next_enter(*objects, replacement.rewrite);
        }
        let prefix = self.duration_prefix(duration);
        if let Replaced::Tokens { .. } = replacement.replaces {
            return super::replacements::lasting_tokens(replacement.rewrite, duration, &prefix);
        }
        if let Replaced::Counters { .. } = replacement.replaces {
            let count = super::replacements::Count::of(replacement.rewrite);
            let clause = self.replaced_number(replacement.replaces, count);
            return format!("{prefix}{clause}");
        }
        if let Replaced::Enters { objects, not_cast } = replacement.replaces {
            return self.lasting_enter(*objects, not_cast, replacement.rewrite, duration, &prefix);
        }
        if let (Replaced::DamageTo(players), Rewrite::DamageLifeFloor(n)) =
            (replacement.replaces, replacement.rewrite)
        {
            let clause = self.life_floor(players, n);
            return format!("{prefix}{clause}");
        }
        let (Replaced::PutInto(&objects, zone), Rewrite::ToZone(instead)) =
            (replacement.replaces, replacement.rewrite)
        else {
            return String::new();
        };
        let clause = self.replaced_put_into(objects, zone, instead, None);
        if duration == Duration::EndOfTurn {
            return clause
                .replacen(" from anywhere,", " from anywhere this turn,", 1)
                .replacen(" would die,", " would die this turn,", 1);
        }
        format!("{prefix}{clause}")
    }

    /// The clause of an [`crate::Effect::ReplaceDamage`]: "until your next turn, if a source
    /// would deal damage to that player or a permanent that player controls, it deals double
    /// that damage instead".
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "the definition check refuses every other change of damage"
    )]
    pub(super) fn lasting_damage(
        &mut self,
        matching: &DamageMatch,
        rewrite: Rewrite,
        duration: Duration,
    ) -> String {
        let dealt = match rewrite {
            Rewrite::Multiply(n) => Dealt::Times(n),
            Rewrite::Plus(n) => Dealt::Plus(n),
            Rewrite::PlusAmount(amount) => Dealt::PlusAmount(*amount),
            Rewrite::SetDamage(n) => Dealt::Exactly(n),
            // "That creature" is the one chosen just before.
            // "All damage that would be dealt this turn to you and permanents you control is
            // dealt to enchanted creature instead."
            Rewrite::DealtTo(to @ Objects::AttachedTo) if duration == Duration::EndOfTurn => {
                return self.redirected_damage(*matching, to).replacen(
                    "would be dealt to",
                    "would be dealt this turn to",
                    1,
                );
            }
            // "... by unblocked creatures this turn is dealt to this creature instead", "all combat
            // damage that would be dealt to you this turn is dealt to target attacking creature".
            Rewrite::DealtTo(to @ (Objects::This | Objects::Target(_)))
                if duration == Duration::EndOfTurn =>
            {
                return self.redirected_damage(*matching, to).replacen(
                    " is dealt to ",
                    " this turn is dealt to ",
                    1,
                );
            }
            Rewrite::DealtTo(Objects::Those)
                if matches!(matching.to, Some(Recipients::Both(..)))
                    && duration == Duration::EndOfTurn =>
            {
                let clause = self.redirected_damage_to(*matching, "the chosen permanent");
                return clause.replacen("would be dealt to", "would be dealt this turn to", 1);
            }
            Rewrite::DealtTo(Objects::Those) => {
                let clause = self.redirected_damage_to(*matching, "that creature");
                let prefix = self.duration_prefix(duration);
                return format!("{prefix}{clause}");
            }
            _ => return self.redirected_next(*matching, rewrite, duration),
        };
        if let Some(clause) = this_turn::each_time(self, matching, dealt, duration) {
            return clause;
        }
        let clause = self.replaced_damage(*matching, dealt);
        if (matching.to.is_none() || matching.players_and_kind().is_some())
            && duration == Duration::EndOfTurn
        {
            return this_turn::said(&clause, rewrite);
        }
        let prefix = self.duration_prefix(duration);
        format!("{prefix}{clause}")
    }
}

/// Whether `filter` asks for creatures, whose damage a card says without "sources".
pub(super) fn asks_for_creatures(filter: Filter) -> bool {
    let creatures = Filter::Types(Types::CREATURE);
    // "By creatures with first strike": creatures and no other type.
    filter == creatures
        || matches!(filter, Filter::All(each) if each.contains(&creatures)
            && each
                .iter()
                .filter(|one| matches!(one, Filter::Types(_)))
                .count()
                == 1)
}

/// "Damage", "combat damage" or "noncombat damage", as [`DamageMatch::combat`] says.
pub(super) fn damage_kind(combat: Option<bool>) -> &'static str {
    match combat {
        None => "damage",
        Some(true) => "combat damage",
        Some(false) => "noncombat damage",
    }
}

/// What a replacement of damage has a source deal instead.
#[derive(Clone, Copy)]
pub(super) enum Dealt {
    /// "That much damage plus N."
    Plus(u8),
    PlusAmount(Amount),
    /// "Damage equal to" the amount, of damage that would be less.
    AtLeast(Amount),
    /// "N damage", of any damage that would be dealt.
    Exactly(u8),
    /// "Double (triple, N times) that damage."
    Times(u8),
    /// "Half that damage, rounded down."
    Half,
    /// "Prevent N of that damage."
    Prevented(u8),
    /// "Prevent X of that damage, where X is" the amount, after "you may " or nothing.
    PreventedX(&'static str, Amount),
    /// "Prevent all but N of that damage."
    AllButPrevented(u8),
}

impl Ctx {
    /// The clause of a replacement that changes how much damage is dealt
    /// ([`crate::Replaced::Damage`]): "if a source would deal damage to a permanent or player,
    /// it deals double that damage to that permanent or player instead" (Furnace of Rath), "if
    /// a red source you control would deal damage to an opponent or a permanent an opponent
    /// controls, it deals that much damage plus 2 instead" (Torbran, Thane of Red Fell).
    pub(super) fn replaced_damage(&mut self, matching: DamageMatch, dealt: Dealt) -> String {
        let source = if matching.source == Filter::Any {
            "a source".to_owned()
        } else if let Filter::OneOf(one @ (&Objects::This | &Objects::AttachedTo)) = matching.source
        {
            self.one_damaged(*one)
        } else {
            // "A creature you control", not "a creature source you control".
            self.noun(matching.source, Kind::Source)
                .indefinite(Kind::Source)
                .replace(" creature source", " creature")
        };
        let source = another(matching.source, source);
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        // "If equipped creature would deal combat damage, it deals double that damage instead":
        // of the host's damage, whatever it is dealt to goes unsaid.
        let hosts_own =
            matching.to.is_none() && matching.source == Filter::OneOf(&Objects::AttachedTo);
        let host = Recipients::Permanents(Objects::AttachedTo);
        let that = match matching.to {
            None if hosts_own => "",
            Some(to) if to == host && matching.source != Filter::Any => {
                &format!(" to {}", self.attached_to())
            }
            None => " to that permanent or player",
            Some(Recipients::Players(Players::EachPlayer | Players::Enchanted)) => {
                " to that player"
            }
            Some(_) => "",
        };
        // "If a red source you control would deal an amount of noncombat damage less than Ojer
        // Axonil's power to an opponent, that source deals damage equal to Ojer Axonil's power
        // instead."
        if let Dealt::AtLeast(amount) = dealt {
            let least = self.amount(amount);
            return format!(
                "if {source} would deal an amount of {damage} less than {least} to {to}, that \
                 source deals damage equal to {least} instead"
            );
        }
        let dealt = match dealt {
            Dealt::Exactly(n) => {
                let source = source.replacen("a source", "any source", 1);
                return format!(
                    "if {source} would deal 1 or more {damage} to {to}, it deals {n} damage{that} instead"
                );
            }
            Dealt::Prevented(n) => {
                return format!(
                    "if {source} would deal {damage} to {to}, prevent {n} of that damage"
                );
            }
            Dealt::PreventedX(may, amount) => {
                let x = self.where_x_is(amount);
                return format!(
                    "if {source} would deal {damage} to {to}, {may}prevent X of that damage{x}"
                );
            }
            Dealt::AllButPrevented(n) => {
                let to = self.another(matching).unwrap_or(to);
                return format!(
                    "if {source} would deal {damage} to {to}, prevent all but {n} of that damage"
                );
            }
            // Said above.
            Dealt::AtLeast(_) => String::new(),
            Dealt::PlusAmount(Amount::X) => "that much damage plus X".to_owned(),
            Dealt::PlusAmount(amount) => format!(
                "that much damage plus an amount of damage equal to {}",
                self.amount(amount)
            ),
            Dealt::Plus(n) => format!("that much damage plus {n}"),
            Dealt::Half => "half that damage, rounded down,".to_owned(),
            Dealt::Times(2) => "double that damage".to_owned(),
            Dealt::Times(3) => "triple that damage".to_owned(),
            Dealt::Times(n) => format!("{} times that damage", number(n)),
        };
        let to = if hosts_own {
            String::new()
        } else {
            format!(" to {to}")
        };
        format!("if {source} would deal {damage}{to}, it deals {dealt}{that} instead")
    }
}

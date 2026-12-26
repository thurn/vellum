//! How instructions deal, prevent, or replace damage: "prevent the next 4 damage that
//! would be dealt to any target this turn", "the next time a red source of your choice would
//! deal damage to you this turn, prevent that damage".

use super::Ctx;
use super::filters::Kind;
use super::words::{list, number, with_article};
use crate::Zone;
use crate::ability::Ability;
use crate::characteristics::Types;
use crate::continuous::{DamageMatch, Duration, Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{Amount, DividedTotal, Objects, Players, PreventSide, Prevention, Recipients};
use crate::filter::Filter;
use crate::index::AbilityIx;
use crate::trigger::TriggerEvent;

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
        if let Amount::Divided { spec, total } = amount {
            // "If X is 6 or more, [this] deals twice X damage divided as you choose among them
            // instead."
            if let DividedTotal::Of(&Amount::If {
                condition,
                then,
                otherwise: &Amount::X,
            }) = total
            {
                let recipients = self.divided_recipients(spec, total);
                let this = self.this_word();
                let condition = self.condition(*condition);
                let then = self.amount(*then);
                return vec![format!(
                    "{this} deals X damage divided as you choose among {recipients}. If {condition}, {} deals {then} damage divided as you choose among them instead",
                    self.this_word()
                )];
            }
            let damage = match total {
                DividedTotal::Fixed(n) => format!("{n} damage"),
                DividedTotal::X => "X damage".to_owned(),
                DividedTotal::Of(amount) => {
                    self.announce_x(*amount);
                    "X damage".to_owned()
                }
            };
            let recipients = self.divided_recipients(spec, total);
            return vec![format!(
                "{} deals {damage} divided as you choose among {recipients}",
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
                | Recipients::PlayersWho(..) => self.recipients(to),
            };
            let damage = if let Amount::Fixed(_) | Amount::X = amount {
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
            Recipients::Permanents(objects) => self.objects(objects),
            Recipients::AttackedBy(attacker) => self.attacked_by(attacker),
            // "Any target": the one target, said once.
            Recipients::Both(Players::Target(a), Objects::Target(b)) if a == b => {
                self.objects(Objects::Target(b))
            }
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

    /// "Prevent all damage that red sources would deal to creatures you control this turn"
    /// ([`Prevention::AllFromAnySource`]).
    fn prevention_from_sources(
        &mut self,
        to: Recipients,
        subject: String,
        from: Option<&'static Filter>,
        damage: &str,
    ) -> String {
        let to = if let Recipients::Permanents(Objects::All { filter, .. }) = to {
            self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
        } else {
            subject
        };
        let sources = from.map_or_else(
            || "sources".to_owned(),
            |from| self.noun(*from, Kind::Source).plural(Kind::Source),
        );
        format!("prevent all {damage} that {sources} would deal to {to} this turn")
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
        let subject = match (prevention, to) {
            (Prevention::All, Recipients::Permanents(Objects::Target(n)))
                if let Some(spec) = self.targets.get(n.index()).copied()
                    && !spec.several() =>
            {
                self.target(n)
                    .unwrap_or_else(|| self.noun(spec.filter, Kind::Permanent).that_permanent())
            }
            _ => self.recipients(to),
        };
        let damage = if combat_only {
            "combat damage"
        } else {
            "damage"
        };
        if prevention == Prevention::AllFromSources {
            return self.prevention_by_all(to, subject, from, damage);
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
        let everything = side == PreventSide::To
            && matches!(
                to,
                Recipients::Both(
                    Players::EachPlayer,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Any,
                    }
                )
            );
        // "Prevent all combat damage that would be dealt this turn by target attacking
        // creature": how long comes before the target that deals it.
        if side == PreventSide::By
            && source.is_none()
            && prevention == Prevention::All
            && subject.starts_with("target ")
            && subject.contains(" with ")
        {
            return format!("prevent all {damage} that would be dealt this turn by {subject}");
        }
        let event = match (side, source.as_deref()) {
            (_, None) if everything => "would be dealt".to_owned(),
            (PreventSide::To, Some(source)) => {
                format!("{source} would deal to {subject}")
            }
            (_, Some(source)) => format!("would be {dealt} {subject} from {source}"),
            (_, None) => format!("would be {dealt} {subject}"),
        };
        match prevention {
            Prevention::All | Prevention::AllFromSources | Prevention::AllFromAnySource => {
                format!("prevent all {damage} that {event} this turn")
            }
            Prevention::Next(n) => format!("prevent the next {n} {damage} that {event} this turn"),
            Prevention::NextTime if side == PreventSide::To => {
                let source = source.as_deref().unwrap_or("a source");
                format!(
                    "the next time {source} would deal {damage} to {subject} this turn, prevent that \
                     damage"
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
            Prevention::NextTime => {
                format!("the next time {damage} {event} this turn, prevent that damage")
            }
        }
    }
}

impl Ctx {
    /// "When damage is prevented this way, this deals that much damage to that source's
    /// controller", after a shield whose `then` is `ability`.
    pub(super) fn when_prevented(&mut self, ability: AbilityIx) -> Vec<String> {
        // "If damage is prevented this way, create that many ... tokens".
        let rider = self
            .face
            .and_then(|face| face.abilities.get(ability.index()))
            .filter(|rider| rider.replacement() == Some(&crate::Replacement::IF_PREVENTED));
        if let Some(rider) = rider {
            let mut clauses = self.body(rider.body());
            if let Some(first) = clauses.first_mut() {
                *first = format!(
                    "if damage is prevented this way, {}",
                    super::words::uncapitalized(first)
                );
            }
            return clauses;
        }
        let saved = self.that_player.replace("that source's controller");
        let clauses = self.reflexive_led("damage is prevented this way", ability, false);
        self.that_player = saved;
        clauses
    }

    /// The clause of a static prevention of all damage to players
    /// ([`crate::Replaced::DamageTo`]): "prevent all damage that would be dealt to you".
    pub(super) fn prevented_to(&mut self, players: Players) -> String {
        format!(
            "prevent all damage that would be dealt to {}",
            self.player(players)
        )
    }

    /// A prohibition may apply to every source or only the ones the rule names.
    pub(super) fn unpreventable(&mut self, combat_only: bool, source: Option<Filter>) -> String {
        let damage = damage_kind(combat_only.then_some(true));
        let by = source.map_or_else(String::new, |filter| {
            format!(" that would be dealt by {}", self.damage_sources(filter))
        });
        format!("{damage}{by} can't be prevented")
    }

    /// "By creatures" and "by artifact creatures", but "by artifact sources".
    fn damage_sources(&mut self, source: Filter) -> String {
        let kind = if asks_for_creatures(source) {
            Kind::Permanent
        } else {
            Kind::Source
        };
        self.noun(source, kind).plural(kind)
    }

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

    /// "This creature" or "enchanted creature", of a prevention about one object.
    fn one_damaged(&mut self, one: Objects) -> String {
        if one == Objects::This {
            self.this_word()
        } else {
            self.objects(one)
        }
    }

    /// The clause of an [`crate::Effect::ReplaceUntil`]: "if a card would be put into your
    /// graveyard from anywhere this turn, exile it instead", or "until end of turn, if you would
    /// put one or more +1/+1 counters on a creature you control, put that many plus one +1/+1
    /// counters on it instead", or "until end of turn, if one or more tokens would be created under
    /// your control, twice that many of those tokens are created instead", or "until your next turn,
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
        if let (Replaced::Tokens { .. }, Rewrite::Multiply(n)) =
            (replacement.replaces, replacement.rewrite)
        {
            let times = match n {
                2 => "twice".to_owned(),
                n => format!("{} times", number(n)),
            };
            return format!(
                "{prefix}if one or more tokens would be created under your control, {times} that \
                 many of those tokens are created instead"
            );
        }
        if let Replaced::Counters { .. } = replacement.replaces {
            let count = super::replacements::Count::of(replacement.rewrite);
            let clause = self.replaced_number(replacement.replaces, count);
            return format!("{prefix}{clause}");
        }
        if let (Replaced::Enters { objects, .. }, Rewrite::EntersWithCounters(kind, n)) =
            (replacement.replaces, replacement.rewrite)
        {
            let clause = self.each_enters_with_counters(*objects, kind, *n);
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
            _ => return String::new(),
        };
        let clause = self.replaced_damage(*matching, dealt);
        // "If a source you control would deal noncombat damage to a permanent or player this
        // turn, it deals that much damage plus X instead."
        if (matching.to.is_none() || matching.players_and_kind().is_some())
            && duration == Duration::EndOfTurn
        {
            return clause
                .replacen(", it deals", " this turn, it deals", 1)
                .replacen(" to that permanent or player instead", " instead", 1);
        }
        let prefix = self.duration_prefix(duration);
        format!("{prefix}{clause}")
    }
}

/// Whether `objects` are all battles, whoever controls or protects them.
fn of_any_battle(objects: Objects) -> bool {
    matches!(objects, Objects::All { filter, .. } if filter == Filter::Types(Types::BATTLE))
}

/// Whether `filter` asks for creatures, whose damage a card says without "sources".
fn asks_for_creatures(filter: Filter) -> bool {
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
    /// "Double (triple, N times) that damage."
    Times(u8),
    /// "Prevent N of that damage."
    Prevented(u8),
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
        } else {
            // "A creature you control", not "a creature source you control".
            self.noun(matching.source, Kind::Source)
                .indefinite(Kind::Source)
                .replace(" creature source", " creature")
        };
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        let that = if matching.to.is_none() {
            " to that permanent or player"
        } else {
            ""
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
            Dealt::Prevented(n) => {
                return format!(
                    "if {source} would deal {damage} to {to}, prevent {n} of that damage"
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
            Dealt::Times(2) => "double that damage".to_owned(),
            Dealt::Times(3) => "triple that damage".to_owned(),
            Dealt::Times(n) => format!("{} times that damage", number(n)),
        };
        format!("if {source} would deal {damage} to {to}, it deals {dealt}{that} instead")
    }

    /// "If a source you control would deal damage to an opponent, prevent that damage and each
    /// opponent mills that many cards" ([`crate::Rewrite::PreventAndMill`]), or "if damage would
    /// be dealt to you, prevent that damage and mill twice that many cards"
    /// ([`crate::Rewrite::PreventAndMillTimes`]).
    pub(super) fn prevented_to_mill(
        &mut self,
        matching: DamageMatch,
        players: Players,
        times: u8,
    ) -> String {
        let many = match times {
            1 => "that many cards".to_owned(),
            2 => "twice that many cards".to_owned(),
            n => format!("{} times that many cards", number(n)),
        };
        let source = self.noun(matching.source, Kind::Source);
        let source = source.indefinite(Kind::Source);
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        let mills = self.clause(players, ("mill", "mills"), |_| many.clone());
        if matching.source == Filter::Any {
            return format!("if {damage} would be dealt to {to}, prevent that damage and {mills}");
        }
        format!("if {source} would deal {damage} to {to}, prevent that damage and {mills}")
    }

    /// "If this creature would deal combat damage to a player, prevent that damage. This creature's
    /// controller and that player each draw half that many cards, rounded down"
    /// ([`crate::Rewrite::PreventAndBothDrawHalf`]).
    pub(super) fn prevented_and_both_draw(&mut self, matching: DamageMatch) -> String {
        let this = self.this_word();
        let damage = damage_kind(matching.combat);
        let to = matching
            .to
            .map_or_else(|| "a player".to_owned(), |to| self.one_recipient(to));
        let owner = super::words::capitalized(&this);
        format!(
            "if {this} would deal {damage} to {to}, prevent that damage. {owner}'s controller and \
             that player each draw half that many cards, rounded down"
        )
    }

    /// "All damage that would be dealt to you and other permanents you control is dealt to this
    /// creature instead" ([`crate::Rewrite::DealtTo`]).
    pub(super) fn redirected_damage(&mut self, matching: DamageMatch, instead: Objects) -> String {
        let whom = match matching.to {
            None => "players and permanents".to_owned(),
            Some(Recipients::Players(players) | Recipients::PlayersWho(players, _)) => {
                self.player(players)
            }
            Some(Recipients::Permanents(objects) | Recipients::AttackedBy(objects)) => {
                self.counted_objects(objects)
            }
            Some(Recipients::Both(players, objects)) => {
                let permanents = self.counted_objects(objects);
                format!("{} and {permanents}", self.player(players))
            }
        };
        let source = if matching.source == Filter::Any {
            String::new()
        } else {
            let source = self.noun(matching.source, Kind::Source);
            format!(" by {}", source.plural(Kind::Source))
        };
        let damage = match matching.combat {
            None => "damage",
            Some(true) => "combat damage",
            Some(false) => "noncombat damage",
        };
        let instead = self.objects(instead);
        format!("all {damage} that would be dealt to {whom}{source} is dealt to {instead} instead")
    }

    /// One player or permanent of `to`, as a replacement of damage names who would be dealt
    /// it: "an opponent", "a creature you control", "an opponent or a permanent an opponent
    /// controls".
    pub(super) fn one_recipient(&mut self, to: Recipients) -> String {
        let player = |players: Players| {
            if players == Players::You {
                "you"
            } else if players == Players::EachOpponent {
                "an opponent"
            } else if players == Players::ThatPlayer {
                "that player"
            } else {
                "a player"
            }
            .to_owned()
        };
        let mut permanent = |objects: Objects| {
            if let Objects::All { filter, .. } = objects {
                if filter == Filter::Whose(&Players::ThatPlayer) {
                    return "a permanent that player controls".to_owned();
                }
                self.noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent)
            } else if objects == Objects::This {
                self.this_word()
            } else if let Objects::Other(&Objects::All { filter, .. }) = objects {
                // "Other creatures you control", all of them.
                format!(
                    "other {}",
                    self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
                )
            } else {
                "a permanent".to_owned()
            }
        };
        match to {
            Recipients::Players(players) | Recipients::PlayersWho(players, _) => player(players),
            Recipients::Permanents(objects) | Recipients::AttackedBy(objects) => permanent(objects),
            Recipients::Both(players, objects) => {
                let permanents = permanent(objects);
                // "A player or battle", of any battle.
                let permanents = if of_any_battle(objects) {
                    "battle"
                } else {
                    &permanents
                };
                format!("{} or {permanents}", player(players))
            }
        }
    }
}

/// "If a source would deal damage to you, prevent that damage and put an incarnation counter on
/// this enchantment" ([`Rewrite::PreventAndPutCounter`]).
pub(super) fn prevented_for_a_counter(whom: &str, this: &str, kind: CounterKind) -> String {
    let counter = with_article(kind.name());
    format!(
        "if a source would deal damage to {whom}, prevent that damage and put {counter} counter \
         on {this}"
    )
}

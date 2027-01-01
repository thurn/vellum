//! How instructions deal, prevent, or replace damage: "prevent the next 4 damage that
//! would be dealt to any target this turn", "the next time a red source of your choice would
//! deal damage to you this turn, prevent that damage".

pub(super) use self::partly::source_controller_draws;
pub(super) use self::recipient::prevented_for_a_counter;
pub(super) use self::replaced::{Dealt, asks_for_creatures, damage_kind};
use super::Ctx;
use super::filters::Kind;
use super::words::{list, number};
use crate::Zone;
use crate::characteristics::Types;
use crate::continuous::{DamageMatch, Duration, Rewrite, SourceBound};
use crate::effect::{
    Amount, Condition, Effect, Objects, Players, PreventSide, Prevention, Recipients,
};
use crate::filter::Filter;
use crate::trigger::TriggerEvent;

mod from_sources;
mod limited;
mod milled;
mod partly;
mod recipient;
mod redirect;
mod replaced;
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

    /// "This deals damage equal to that amount to target creature. If excess damage would be dealt to
    /// that creature this way, instead that damage is dealt to that creature's controller", and
    /// `then` in the same sentence.
    pub(super) fn excess_to_controller(
        &mut self,
        to: Objects,
        amount: Amount,
        then: &str,
    ) -> Vec<String> {
        let mut clauses = self.deal_damage(Recipients::Permanents(to), amount);
        clauses.push(format!(
            "if excess damage would be dealt to that creature this way, instead that damage is \
             dealt to that creature's controller{then}"
        ));
        clauses
    }

    /// [`Self::excess_to_controller`] followed by what is done if there was excess: "and you convert
    /// Megatron".
    pub(super) fn excess_then(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Keyword(&vellum_card::KeywordEffect::ExcessToController { to, amount }),
            Effect::If {
                condition: Condition::Did,
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let done = self.effect(then).join(", then ");
        Some(self.excess_to_controller(to, amount, &format!(" and you {done}")))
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

    /// The clause of an [`crate::DamageInstruction::DealDamageSplit`]: "This deals 5 damage to target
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
        // "It deals damage equal to its power to you and any target": one amount, said once.
        if let [(first, amount), (second, other)] = *parts
            && from == Objects::This
            && amount == other
            && amount == Amount::Power(from)
        {
            let to = [self.recipients(first), self.recipients(second)];
            let to = list(&to, "and");
            return vec![format!("{source} deals damage equal to its power to {to}")];
        }
        if let Some(clause) = self.additional_damage(&source, parts) {
            return vec![clause];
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
                    // A target of more than one type is "that permanent".
                    let noun = noun.singular(Kind::Permanent);
                    let noun = if noun.contains(" or ") {
                        "permanent"
                    } else {
                        &noun
                    };
                    format!("that {noun}'s controller")
                }
                Recipients::Players(_)
                | Recipients::Permanents(_)
                | Recipients::Both(..)
                | Recipients::AttackedBy(_)
                | Recipients::PlayersWho(..)
                | Recipients::RandomOpponent
                | Recipients::TargetAndCreatures(_) => self.recipients(to),
            };
            // "X damage to target opponent and half X damage, rounded up, to you": half of
            // the amount another part is dealt is half of the same X.
            let halved = if let Amount::Half { of, round_up } = amount
                && parts.iter().any(|&(_, other)| other == *of)
            {
                Some(if round_up { "up" } else { "down" })
            } else {
                None
            };
            let damage = if let Some(rounded) = halved {
                format!("half X damage, rounded {rounded},")
            } else if let Amount::Fixed(_) | Amount::X | Amount::Difference(_, &Amount::X) = amount
            {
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
            // "They exile a card and this deals 2 damage to that player": "they" is no object.
            Recipients::Players(Players::ThatPlayer) if self.that_player == Some("they") => {
                "that player".to_owned()
            }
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
            Recipients::CARRIED_TARGET
                if !self.trigger.is_some_and(crate::Trigger::is_paid_action) =>
            {
                "that player or planeswalker".to_owned()
            }
            Recipients::CARRIED_TARGET | Recipients::DAMAGED => {
                "that permanent or player".to_owned()
            }
            // "That player and each creature that player controls".
            Recipients::Both(
                Players::ThatPlayer,
                Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    players: Players::ThatPlayer,
                    filter,
                },
            ) => {
                let kind = Kind::Permanent;
                let one = self.noun(filter, kind).singular(kind);
                let who = self.player(Players::ThatPlayer);
                format!("{who} and each {one} {who} controls")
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
            // "You and planeswalkers you control".
            Recipients::Both(
                Players::You,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: filter @ Filter::All(parts),
                },
            ) if parts.contains(&Filter::Types(Types::PLANESWALKER))
                && parts.contains(&Filter::Whose(&Players::You)) =>
            {
                let covered = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("you and {covered}")
            }
            // "Each opponent and planeswalker it has dealt damage to this game".
            Recipients::Both(
                Players::DealtDamageByThis,
                Objects::All {
                    filter:
                        Filter::All(
                            [
                                Filter::Types(Types::PLANESWALKER),
                                Filter::DealtDamageByThis,
                            ],
                        ),
                    ..
                },
            ) => "each opponent and planeswalker it has dealt damage to this game".to_owned(),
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

    /// "Prevent X of that damage" ([`crate::Prevention::OfThisDamage`]).
    fn of_this_damage(&mut self, amount: crate::effect::Amount) -> String {
        // The X a player chose as they paid, the instruction before.
        if amount == crate::effect::Amount::X {
            return "prevent X of that damage, where X is the amount of mana that player paid this \
                    way"
                .to_owned();
        }
        let x = self.where_x_is(amount);
        format!("prevent X of that damage{x}")
    }

    /// The clause of an [`crate::DamageInstruction::PreventDamage`].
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
        if let Prevention::NextFrom(n, source) = prevention {
            return format!(
                "prevent the next {n} {damage} that would be dealt to {subject} by {} this turn",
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
            // The source chosen earlier in the effect.
            if let Filter::OneOf(Objects::Those) = filter {
                return "it".to_owned();
            }
            let kind = chosen_kind(prevention);
            let noun = self.noun(*filter, kind).indefinite(kind);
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
        // "Prevent all combat damage that would be dealt this combat by it".
        if side == PreventSide::By && source.is_none() && prevention == Prevention::AllThisCombat {
            return format!("prevent all {damage} that would be dealt this combat by {subject}");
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
            Prevention::AllThisCombat => {
                format!("prevent all {damage} that {event} this combat")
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
            Prevention::Next(n) | Prevention::NextFrom(n, _) | Prevention::NextAndGainLife(n) => {
                format!("prevent the next {n} {damage} that {event} this turn")
            }
            Prevention::NextAmount(amount) => {
                let x = self.where_x_is(*amount);
                format!("prevent the next X {damage} that {event} this turn{x}")
            }
            Prevention::NextTime
            | Prevention::NextTimeThen(_)
            | Prevention::NextTimeDealtBack
            | Prevention::NextTimeDealtBackIf(_)
                if side == PreventSide::To =>
            {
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
            Prevention::NextTimeAllBut(n) => {
                let source = source.unwrap_or("a source");
                format!(
                    "the next time {source} would deal {damage}{whom} this turn, prevent all but \
                     {n} of that damage"
                )
            }
            Prevention::NextTimeHalfRoundedDown => {
                let source = source.unwrap_or("a source");
                format!(
                    "the next time {source} would deal {damage}{whom} this turn, prevent half that \
                     damage, rounded down"
                )
            }
            // "Choose target creature. If a spell or ability that targets that creature ..."
            Prevention::CausedByTargeting => format!(
                "choose {subject}. If a spell or ability that targets that creature would cause a \
                 source to deal {damage} to that creature this turn, prevent that damage"
            ),
            Prevention::OfThisDamage(amount) => self.of_this_damage(*amount),
            Prevention::NextTime
            | Prevention::NextTimeThen(_)
            | Prevention::NextTimeDealtBack
            | Prevention::NextTimeDealtBackIf(_)
            | Prevention::NextTimeFromSources => {
                format!("the next time {damage} {event} this turn, prevent that damage")
            }
        }
    }
}

/// What a chosen source is named as. "An unblocked creature of your choice": a shield that prevents
/// all but some of the damage names a creature as the permanent it is, not as a source.
fn chosen_kind(prevention: Prevention) -> Kind {
    if matches!(prevention, Prevention::NextTimeAllBut(_)) {
        Kind::Permanent
    } else {
        Kind::Source
    }
}

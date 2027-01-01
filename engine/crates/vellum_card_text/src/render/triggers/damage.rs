//! The wording of damage triggers: a player dealt damage, "whenever you're dealt damage", and the
//! source side, "whenever this creature deals combat damage to a player", "deals noncombat damage
//! to an opponent", "deals combat damage to a creature".

use super::super::filters::{Kind, names_noncreatures};
use super::Ctx;
use crate::Filter;
use crate::continuous::Duration;
use crate::effect::{Objects, Players};
use crate::trigger::{DamageTaker, Dealing, DealtTo, Exact, Subject, Trigger, TriggerEvent};

pub(super) const fn damage_phrase(dealing: Dealing) -> &'static str {
    match dealing {
        Dealing::Any => "damage",
        Dealing::Combat => "combat damage",
        Dealing::Noncombat => "noncombat damage",
    }
}

impl Ctx {
    /// A player dealt damage: "whenever you're dealt damage", "whenever an opponent is dealt
    /// combat damage", and with the source named, "whenever a creature deals damage to you",
    /// "whenever a source deals damage to you". The permanent form is
    /// [`Ctx::object_trigger_text`]'s.
    pub(super) fn dealt_damage_text(
        &mut self,
        trigger: &Trigger,
        to: DamageTaker,
        dealing: Dealing,
    ) -> String {
        let damage = damage_phrase(dealing);
        // "Whenever one or more Heroes you control deal damage to a player".
        if trigger.is_batched_by_source()
            && let Some(sources) = self.batched_subject(trigger, Kind::Permanent)
        {
            // "Whenever one or more creatures an opponent controls deal combat damage to one or
            // more of your opponents", which says them so where each of several players controls
            // sources, and "deal damage to your opponents" where all the sources are yours.
            if to == DamageTaker::PlayersByController {
                let theirs = sources.replace("your opponents control", "an opponent controls");
                let whom = match trigger.whose {
                    Players::EachOpponent if theirs == sources => "your opponents",
                    Players::EachOpponent => "one or more of your opponents",
                    _ => "one or more players",
                };
                return format!("whenever {theirs} deal {damage} to {whom}");
            }
            let (whom, _) = self.trigger_player(trigger.whose);
            let whom = of_any_creature(trigger, whom);
            return format!("whenever {sources} deal {damage} to {whom}");
        }
        if trigger.batched {
            let whom = match trigger.whose {
                Players::EachOpponent => "opponents",
                _ => "players",
            };
            return format!("whenever one or more {whom} are dealt {damage}");
        }
        let (whom, third) = self.trigger_player(trigger.whose);
        // "One of the chosen players" is what the damage is dealt to, not who is dealt it.
        if trigger.whose == Players::OneOfChosen {
            return format!("whenever {damage} is dealt to {whom}");
        }
        if to == DamageTaker::PlayerOrPlaneswalker {
            let control = if third { "controls" } else { "control" };
            return format!(
                "whenever {damage} is dealt to {whom} or a planeswalker {whom} {control}"
            );
        }
        if let DamageTaker::PermanentByMatching(sources) = to {
            let subject = match trigger.subject {
                Subject::Carried(_) => "that creature".to_owned(),
                other => self.damaged_permanent(other),
            };
            let source = self
                .noun(*sources, Kind::Permanent)
                .indefinite(Kind::Permanent);
            let when = match trigger.until {
                Some(Duration::EndOfTurn) => " this turn",
                _ => "",
            };
            return format!("whenever {subject} is dealt {damage} by {source}{when}");
        }
        if to == DamageTaker::PermanentBySource {
            let subject = self.damaged_permanent(trigger.subject);
            // Only a creature deals combat damage (CR 510.1).
            let source = match dealing {
                Dealing::Combat => "a creature",
                Dealing::Any | Dealing::Noncombat => "a source",
            };
            return format!("whenever {source} deals {damage} to {subject}");
        }
        if !matches!(
            to,
            DamageTaker::PlayerBySource | DamageTaker::PlayerOrPermanentBySource
        ) {
            let verb = match (trigger.whose, third) {
                (Players::You, _) => "you're".to_owned(),
                (_, true) => format!("{whom} is"),
                (_, false) => format!("{whom} are"),
            };
            return format!("whenever {verb} dealt {damage}");
        }
        let or_permanent = to == DamageTaker::PlayerOrPermanentBySource;
        let source = match trigger.subject {
            Subject::A(crate::Filter::Any) => "a source".to_owned(),
            // A spell deals damage too (CR 120.1), so the source is no permanent.
            Subject::A(crate::Filter::Whose(&Players::EachOpponent)) => {
                "a source an opponent controls".to_owned()
            }
            Subject::A(crate::Filter::Whose(&Players::You)) => "a source you control".to_owned(),
            Subject::A(filter @ (crate::Filter::Chosen(_) | crate::Filter::ColorWords(_))) => {
                self.noun(filter, Kind::Source).indefinite(Kind::Source)
            }
            Subject::A(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            Subject::Another(filter) => format!(
                "another {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::AttachedTo => self.attached_to(),
            Subject::This
            | Subject::ThisOr(_)
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => self.this.clone(),
        };
        let permanent = match trigger.whose {
            _ if !or_permanent => String::new(),
            Players::You => " or a permanent you control".to_owned(),
            Players::EachOpponent => " or a permanent an opponent controls".to_owned(),
            _ => " or a permanent they control".to_owned(),
        };
        format!("whenever {source} deals {damage} to {whom}{permanent}")
    }

    /// "A spell or ability you control", what causes the event of a trigger.
    pub(super) fn caused_by_text(&mut self, by: Players) -> String {
        let (who, third) = self.trigger_player(by);
        let control = if third { "controls" } else { "control" };
        format!("a spell or ability {who} {control}")
    }

    /// The event of a trigger on exactly a number of damage or life ([`TriggerEvent::Exactly`]).
    pub(super) fn exact_text(&mut self, trigger: &Trigger, exact: Exact) -> String {
        let source = match trigger.subject {
            Subject::A(Filter::Any) => "a source".to_owned(),
            Subject::A(Filter::Whose(&whose)) => {
                let (who, third) = self.trigger_player(whose);
                let control = if third { "controls" } else { "control" };
                format!("a source {who} {control}")
            }
            Subject::Another(Filter::Whose(&whose)) => {
                let (who, third) = self.trigger_player(whose);
                let control = if third { "controls" } else { "control" };
                format!("another source {who} {control}")
            }
            subject => self.damaged_permanent(subject),
        };
        let (whom, _) = self.trigger_player(trigger.whose);
        match exact {
            Exact::DamageToPlayer(n) => {
                format!("whenever {source} deals exactly {n} damage to {whom}")
            }
            Exact::DamageToEach(n) => {
                format!("whenever {source} deals exactly {n} damage to a permanent or player")
            }
            Exact::DamageToAny(n) => format!(
                "whenever {source} deals damage, if at least one permanent or player was dealt \
                 exactly {n} of that damage"
            ),
            Exact::LifeLostToEffect { by, n } => {
                let cause = self.caused_by_text(by);
                format!("whenever {cause} causes {whom} to lose exactly {n} life")
            }
        }
    }

    /// The permanent a source deals damage to: "this creature", "a creature you control".
    fn damaged_permanent(&mut self, subject: Subject) -> String {
        match subject {
            Subject::A(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            Subject::Another(filter) => format!(
                "another {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::AttachedTo => self.attached_to(),
            Subject::This
            | Subject::ThisOr(_)
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => self.this.clone(),
        }
    }

    /// What [`TriggerEvent::DealsDamage`] says the source does: "deals 4 or more damage", the
    /// total to every recipient at once, or "to an opponent" what one player is dealt, else [`Ctx::deals_damage_verb`]. "With the chosen name"
    /// ends the subject before it, and "this turn" follows a granted trigger's event.
    pub(super) fn deals_damage(&mut self, trigger: &Trigger) -> String {
        let TriggerEvent::DealsDamage {
            dealing,
            to,
            at_least: least,
            exactly_toughness,
        } = trigger.event
        else {
            unreachable!("only a trigger on dealing damage is rendered here");
        };
        let deals = match least {
            Some(n @ 2..) if to == DealtTo::Player => {
                let (whom, _) = self.trigger_player(trigger.whose);
                format!("{} to {whom}", at_least(dealing, n))
            }
            Some(n @ 2..) => at_least(dealing, n),
            // "A red source you control" may be a spell that damages players and permanents alike.
            Some(_)
                if to == DealtTo::Anything
                    && dealing == Dealing::Any
                    && matches!(&trigger.subject, Subject::A(filter)
                        if super::acting::is_a_source_of_a_color(filter)) =>
            {
                "deals damage to one or more permanents and/or players".to_owned()
            }
            // Any damage at all: "deals combat damage".
            Some(_) | None => self.deals_damage_verb(trigger.whose, dealing, to, least.is_some()),
        };
        let named = if trigger.chosen_name {
            "with the chosen name "
        } else {
            ""
        };
        let duration = match trigger.until {
            Some(Duration::EndOfTurn) => " this turn",
            Some(Duration::EndOfCombat) => " this combat",
            _ => "",
        };
        let equal = if exactly_toughness {
            format!(" equal to {}'s toughness", damaged(to))
        } else {
            String::new()
        };
        format!("{named}{deals}{equal}{duration}")
    }

    /// What the source does: "deals damage", "deals combat damage to a player", "deals damage
    /// to an opponent", "deals combat damage to a player or planeswalker", "deals combat
    /// damage to a creature", or "deals damage to one or more creatures" when all it deals at one
    /// time counts once (`in_all`).
    fn deals_damage_verb(
        &mut self,
        whose: Players,
        dealing: Dealing,
        to: DealtTo,
        in_all: bool,
    ) -> String {
        let damage = match dealing {
            Dealing::Any => "deals damage",
            Dealing::Combat => "deals combat damage",
            Dealing::Noncombat => "deals noncombat damage",
        };
        let planeswalker = match to {
            DealtTo::Anything => return damage.to_owned(),
            DealtTo::Permanent(filter) if in_all => {
                let permanents = self
                    .noun(*filter, Kind::Permanent)
                    .some_of_each(Kind::Permanent);
                return format!("{damage} to one or more {permanents}");
            }
            // "Deals damage to this creature", of whatever the source is.
            DealtTo::Permanent(&Filter::OneOf(&Objects::This)) => {
                return format!("{damage} to {}", self.this);
            }
            // "Deals damage to enchanted planeswalker".
            DealtTo::Permanent(&Filter::OneOf(&Objects::AttachedTo)) => {
                return format!("{damage} to {}", self.attached_to());
            }
            DealtTo::Permanent(filter) => {
                let permanent = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                return format!("{damage} to {permanent}");
            }
            // "That targets only a single creature deals damage to that creature."
            DealtTo::SoleTarget(filter) => {
                let one = self
                    .noun(*filter, Kind::Permanent)
                    .singular(Kind::Permanent);
                return format!(
                    "that targets only a single {one} {damage} to {}",
                    damaged(to)
                );
            }
            DealtTo::Player => "",
            DealtTo::PlayerOrPlaneswalker if whose == Players::EachPlayer => " or planeswalker",
            DealtTo::PlayerOrPlaneswalker if whose == Players::You => {
                " or a planeswalker you control"
            }
            DealtTo::PlayerOrPlaneswalker => " or a planeswalker they control",
            DealtTo::PlayerOrBattle => " or battle",
        };
        // "Deals damage to the player who cast Hellish Rebuke", of an ability that the spell grants.
        if self.trigger.is_some_and(Trigger::is_about_the_caster) {
            return format!("{damage} to the player who cast {}", self.name);
        }
        let (mut whom, _) = self.trigger_player(whose);
        if let Some(trigger) = self.trigger {
            whom = of_any_creature(trigger, whom);
        }
        format!("{damage} to {whom}{planeswalker}")
    }
}

/// "To one of your opponents", which a card says where any player's creature may deal the damage,
/// and `whom` otherwise.
pub(super) fn of_any_creature(trigger: &Trigger, whom: String) -> String {
    let anyones = matches!(
        trigger.subject,
        Subject::A(filter) if super::verbs::any_players_creature(&filter)
    );
    if anyones && trigger.whose == Players::EachOpponent {
        "one of your opponents".to_owned()
    } else {
        whom
    }
}

/// "Deals 4 or more damage", "deals 4 or more combat damage".
pub(super) fn at_least(dealing: Dealing, n: u8) -> String {
    let kind = match dealing {
        Dealing::Any => "",
        Dealing::Combat => "combat ",
        Dealing::Noncombat => "noncombat ",
    };
    format!("deals {n} or more {kind}damage")
}

/// What "that creature" names under a damage trigger: the source, or the damaged permanent
/// when the recipient is a permanent ("tap that creature").
pub(super) fn damaged(to: DealtTo) -> &'static str {
    match to {
        DealtTo::Permanent(filter) | DealtTo::SoleTarget(filter)
            if names_noncreatures(filter) == Some(true) =>
        {
            "that permanent"
        }
        DealtTo::Anything
        | DealtTo::Player
        | DealtTo::PlayerOrPlaneswalker
        | DealtTo::PlayerOrBattle
        | DealtTo::Permanent(_)
        | DealtTo::SoleTarget(_) => "that creature",
    }
}

//! The wording of source-side damage triggers: "whenever this creature deals combat damage to
//! a player", "deals noncombat damage to an opponent", "deals combat damage to a creature".

use super::super::filters::{Kind, names_noncreatures};
use super::Ctx;
use crate::Filter;
use crate::continuous::Duration;
use crate::effect::{Objects, Players};
use crate::trigger::{Dealing, DealtTo, Trigger, TriggerEvent};

pub(super) const fn damage_phrase(dealing: Dealing) -> &'static str {
    match dealing {
        Dealing::Any => "damage",
        Dealing::Combat => "combat damage",
        Dealing::Noncombat => "noncombat damage",
    }
}

impl Ctx {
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
            // Any damage at all: "deals combat damage".
            Some(_) | None => self.deals_damage_verb(trigger.whose, dealing, to, least.is_some()),
        };
        let named = if trigger.chosen_name {
            "with the chosen name "
        } else {
            ""
        };
        let duration = if trigger.until == Some(Duration::EndOfTurn) {
            " this turn"
        } else {
            ""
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
        let (whom, _) = self.trigger_player(whose);
        format!("{damage} to {whom}{planeswalker}")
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

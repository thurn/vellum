//! The phrases for holding and taking a player designation (the monarch, the initiative and the
//! city's blessing), for a permanent's designation (monstrous, renowned), and for the game's day
//! and night.

use super::super::filters::Kind;
use super::super::words::{number, with_article};
use super::{Ctx, be};
use crate::PlayerDesignation;
use crate::Types;
use crate::effect::{Condition, Objects, Players};
use crate::filter::Filter;

impl Ctx {
    /// "This creature is monstrous", "it's renowned", or with `is` false, "isn't monstrous":
    /// `objects` having a permanent's designation, `word`.
    pub(super) fn designated(&mut self, objects: Objects, word: &str, is: bool) -> String {
        let what = self.objects(objects);
        format!("{} {word}", be(&what, self.is_plural(objects), is))
    }

    /// "It was attacking or blocking alone", or with `did` false, "it wasn't".
    pub(super) fn fought_alone(&mut self, objects: Objects, did: bool) -> String {
        let what = self.condition_subject(objects);
        let was = if did { "was" } else { "wasn't" };
        format!("{what} {was} attacking or blocking alone")
    }

    /// "It was sacrificed", or with `was` false, "it wasn't sacrificed", of the permanent that the
    /// trigger has just named.
    pub(super) fn sacrificed(&mut self, objects: Objects, was: bool) -> String {
        let was = if was { "was" } else { "wasn't" };
        let what = self.naming(objects, "it".to_owned());
        format!("{what} {was} sacrificed")
    }

    pub(super) fn combat_declaration(&mut self, objects: Objects, did: bool) -> String {
        let what = self.condition_subject(objects);
        let action = if did {
            "attacked or blocked"
        } else {
            "didn't attack or block"
        };
        format!("{what} {action} this combat")
    }

    /// "This creature and at least two other creatures attacked this combat", or with `did` false,
    /// "didn't attack".
    pub(super) fn attacked_alongside(&mut self, objects: Objects, least: u8, did: bool) -> String {
        let what = self.objects(objects);
        let creatures = if least == 1 { "creature" } else { "creatures" };
        let attacked = if did { "attacked" } else { "didn't attack" };
        format!(
            "{what} and at least {} other {creatures} {attacked} this combat",
            number(least)
        )
    }

    /// "That creature had to attack this combat", or with `did` false, "didn't have to attack".
    pub(super) fn had_to_attack(&mut self, objects: Objects, did: bool) -> String {
        let what = self.condition_subject(objects);
        let had = if did { "had" } else { "didn't have" };
        format!("{what} {had} to attack this combat")
    }

    /// "It attacked a battle this turn", or with `did` false, "it didn't attack a battle this turn".
    pub(super) fn attacked_battle(&mut self, objects: Objects, did: bool) -> String {
        let what = self.condition_subject(objects);
        let attacked = if did { "attacked" } else { "didn't attack" };
        format!("{what} {attacked} a battle this turn")
    }

    /// "Equipped creature dealt combat damage to a creature this turn", or with `did` false, "didn't
    /// deal" any.
    pub(super) fn damaged_a_creature(&mut self, objects: Objects, did: bool) -> String {
        let what = self.condition_subject(objects);
        let dealt = if did { "dealt" } else { "didn't deal" };
        format!("{what} {dealt} combat damage to a creature this turn")
    }

    /// "You control a creature that fought this turn", "this creature fought this turn", or with
    /// `did` false, "you don't control a creature that fought this turn" and "didn't fight".
    pub(super) fn fought(&mut self, objects: Objects, did: bool) -> String {
        if let Some(controls) = self.controls_one(objects) {
            let controls = if did {
                controls
            } else {
                super::controls::without_control(&controls, "control", "don't control")
            };
            return format!("{controls} that fought this turn");
        }
        let what = self.objects(objects);
        let fought = if did { "fought" } else { "didn't fight" };
        format!("{what} {fought} this turn")
    }

    /// "That creature was dealt excess damage this turn", or with `was` false, "wasn't dealt" any.
    pub(super) fn received_excess(&mut self, objects: Objects, was: bool) -> String {
        let what = self.objects(objects);
        let was = if was { "was" } else { "wasn't" };
        format!("{what} {was} dealt excess damage this turn")
    }

    /// "This creature dealt damage to another creature this turn", or with `did` false, "didn't
    /// deal" any.
    pub(super) fn damaged_another_creature(&mut self, objects: Objects, did: bool) -> String {
        let what = self.objects(objects);
        let dealt = if did { "dealt" } else { "didn't deal" };
        format!("{what} {dealt} damage to another creature this turn")
    }

    /// "Equipped creature didn't deal combat damage to a creature this turn", of an Equipment that
    /// is attached to one: naming the creature says that there is one.
    pub(super) fn attached_undamaging(&mut self, conditions: &[Condition]) -> Option<String> {
        let [
            Condition::Is(Objects::AttachedTo, Filter::Types(Types::CREATURE)),
            Condition::Not(Condition::DealtCombatDamageToCreatureThisTurn(Objects::AttachedTo)),
        ] = *conditions
        else {
            return None;
        };
        Some(self.damaged_a_creature(Objects::AttachedTo, false))
    }

    /// "It has three or more colored mana symbols in its mana cost", or with `has` false, "it
    /// doesn't have" as many ([`crate::Condition::ColoredManaSymbolsAtLeast`]).
    pub(super) fn colored_symbols(&mut self, objects: Objects, least: u8, has: bool) -> String {
        let what = self.objects(objects);
        let has = if has { "has" } else { "doesn't have" };
        let least = super::super::words::number(least);
        format!("{what} {has} {least} or more colored mana symbols in its mana cost")
    }

    /// "It has a single target", or with `has` false, "it doesn't have" one
    /// ([`crate::Condition::HasSingleTarget`]).
    pub(super) fn single_target(&mut self, objects: Objects, has: bool) -> String {
        // The spell a trigger has just named: "whenever an opponent casts a spell, if it has".
        let what = if objects == Objects::TriggeredOn {
            self.naming(objects, "it".to_owned())
        } else {
            self.condition_subject(objects)
        };
        let has = if has { "has" } else { "doesn't have" };
        format!("{what} {has} a single target")
    }

    /// "It would destroy a land you control", or "wouldn't".
    pub(super) fn would_destroy(&mut self, spell: Objects, objects: Objects, does: bool) -> String {
        let spell = self.objects(spell);
        format!("{spell} {}", self.would_destroy_what(objects, does))
    }

    /// "Would destroy a land you control", or "wouldn't".
    pub(in crate::render) fn would_destroy_what(&mut self, objects: Objects, does: bool) -> String {
        let would = if does { "would" } else { "wouldn't" };
        let what = match objects {
            Objects::All {
                zone: crate::Zone::Battlefield,
                filter,
            } => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            _ => self.objects(objects),
        };
        format!("{would} destroy {what}")
    }

    /// "This creature is paired with another creature", or "isn't" (soulbond, see CR 702.95d).
    pub(super) fn paired(&mut self, objects: Objects, is: bool) -> String {
        self.designated(objects, "paired with another creature", is)
    }

    /// "It's paired with a creature with soulbond", or "isn't" (see CR 702.95a).
    pub(super) fn paired_with_soulbond(&mut self, objects: Objects, is: bool) -> String {
        self.designated(objects, "paired with a creature with soulbond", is)
    }

    /// "You controlled it", or with `did` false, "you didn't control it": `players` having
    /// controlled `objects` as they last were on the battlefield.
    pub(super) fn was_controlled(
        &mut self,
        objects: Objects,
        players: &crate::Players,
        did: bool,
    ) -> String {
        let who = self.player(*players);
        let what = self.objects(objects);
        if did {
            format!("{who} controlled {what}")
        } else {
            format!("{who} didn't control {what}")
        }
    }

    /// [`Condition::ExiledMatching`]: "a Pirate was exiled this way".
    pub(super) fn exiled_matching(&mut self, filter: Filter, did: bool) -> String {
        let noun = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let not = if did { "" } else { "not " };
        format!("{noun} was {not}exiled this way")
    }

    /// "A creature you controlled was destroyed this way", of what a destruction of targets
    /// before it destroyed, "you controlled a creature returned this way", of a return of
    /// every one of a kind to hands, or "you controlled any of them" of anything else.
    pub(super) fn any_was_controlled(
        &mut self,
        objects: Objects,
        players: &crate::Players,
        did: bool,
    ) -> String {
        let who = self.player(*players);
        let text = match (&self.destroyed_target, &self.returned_this_way, objects) {
            (Some(noun), _, Objects::Those) => {
                format!("{noun} {who} controlled was destroyed this way")
            }
            (None, Some(noun), Objects::Those) => {
                format!("{who} controlled {} returned this way", with_article(noun))
            }
            _ => format!("{who} controlled any of {}", self.objects(objects)),
        };
        if did {
            text
        } else {
            format!("it's not true that {text}")
        }
    }
}

impl Ctx {
    /// "A permanent you controlled or a token was destroyed this way", of a destroyed
    /// target.
    pub(super) fn controlled_or_token_destroyed(
        &mut self,
        conditions: &[Condition],
    ) -> Option<String> {
        let [
            Condition::AnyWasControlledBy(Objects::Those, players),
            Condition::Token(Objects::Those),
        ] = *conditions
        else {
            return None;
        };
        self.destroyed_target.as_ref()?;
        let who = self.player(*players);
        Some(format!(
            "a permanent {who} controlled or a token was destroyed this way"
        ))
    }
}

/// "The player who has the initiative", whom a creature of yours attacks.
pub(crate) fn holder_of(designation: PlayerDesignation) -> String {
    holding("the player who", designation, false, true)
}

/// "If you or a player you're attacking has the initiative": you hold it, or a creature of
/// yours attacks the player who does.
pub(super) fn you_or_attacked_holds(conditions: &[Condition]) -> Option<String> {
    let [
        Condition::Holds(Players::You, held),
        Condition::AttackingDesignation(attacked),
    ] = *conditions
    else {
        return None;
    };
    (held == attacked).then(|| holding("you or a player you're attacking", held, false, true))
}

/// "You're the monarch", "you aren't the monarch", "an opponent has the initiative": `who`
/// holding a designation or not, said of "you" when `you`.
pub(super) fn holding(who: &str, designation: PlayerDesignation, you: bool, holds: bool) -> String {
    match (designation, you, holds) {
        // Of [`Players::Monarch`], who is nobody while there is no monarch.
        (PlayerDesignation::Monarch, false, _) if who == "the monarch" => {
            format!("there is {} monarch", if holds { "a" } else { "no" })
        }
        (PlayerDesignation::CitysBlessing, true, true) => "you have the city's blessing".to_owned(),
        (PlayerDesignation::CitysBlessing, true, false) => {
            "you don't have the city's blessing".to_owned()
        }
        (PlayerDesignation::CitysBlessing, false, true) => {
            format!("{who} has the city's blessing")
        }
        (PlayerDesignation::CitysBlessing, false, false) => {
            format!("{who} doesn't have the city's blessing")
        }
        (PlayerDesignation::EnduringStory, true, true) => "you have an enduring story".to_owned(),
        (PlayerDesignation::EnduringStory, true, false) => {
            "you don't have an enduring story".to_owned()
        }
        (PlayerDesignation::EnduringStory, false, true) => format!("{who} has an enduring story"),
        (PlayerDesignation::EnduringStory, false, false) => {
            format!("{who} doesn't have an enduring story")
        }
        (PlayerDesignation::Monarch, true, true) => "you're the monarch".to_owned(),
        (PlayerDesignation::Monarch, true, false) => "you aren't the monarch".to_owned(),
        (PlayerDesignation::Monarch, false, true) => format!("{who} is the monarch"),
        (PlayerDesignation::Monarch, false, false) => format!("{who} isn't the monarch"),
        (PlayerDesignation::Initiative, true, true) => "you have the initiative".to_owned(),
        (PlayerDesignation::Initiative, true, false) => "you don't have the initiative".to_owned(),
        (PlayerDesignation::Initiative, false, true) => format!("{who} has the initiative"),
        (PlayerDesignation::Initiative, false, false) => {
            format!("{who} doesn't have the initiative")
        }
    }
}

/// The verb and the words of taking a designation: "become the monarch", "take the
/// initiative".
pub(in crate::render) fn taking(
    designation: PlayerDesignation,
) -> ((&'static str, &'static str), &'static str) {
    match designation {
        PlayerDesignation::Monarch => (("become", "becomes"), "the monarch"),
        PlayerDesignation::Initiative => (("take", "takes"), "the initiative"),
        PlayerDesignation::CitysBlessing => (("get", "gets"), "the city's blessing"),
        PlayerDesignation::EnduringStory => (("get", "gets"), "an enduring story"),
    }
}

/// "day", "night" or "neither day nor night", as "it's" or "it becomes" goes on.
pub(in crate::render) fn time_of_day(time: crate::TimeOfDay) -> &'static str {
    match time {
        crate::TimeOfDay::Day => "day",
        crate::TimeOfDay::Night => "night",
        crate::TimeOfDay::Neither => "neither day nor night",
    }
}

//! A creature's combat role as an adjective: "attacking", "unblocked", "blocking", "blocked",
//! and the alternatives "attacking or blocking".

use super::super::Ctx;
use super::Noun;
use crate::effect::{Objects, Players};
use crate::filter::{CombatSide, Filter};
use crate::trigger::Subject;

/// The combat role filters and their adjectives.
const ROLES: [(Filter, &str); 4] = [
    (Filter::Attacking, "attacking"),
    (Filter::Unblocked, "unblocked"),
    (Filter::Blocking, "blocking"),
    (Filter::Blocked, "blocked"),
];

/// The adjective for a combat role filter, or `None` for any other filter.
pub(super) fn adjective(filter: Filter) -> Option<&'static str> {
    ROLES
        .iter()
        .find(|(role, _)| *role == filter)
        .map(|&(_, word)| word)
}

/// Adds a combat role's adjective before any excluded subtype, whichever the filter names
/// first: "attacking non-Human creature".
pub(super) fn add_adjective(noun: &mut Noun, filter: Filter) {
    let at = (noun.adjectives.iter())
        .position(|word| word.starts_with("non-"))
        .unwrap_or(noun.adjectives.len());
    let said = adjective(filter).map(str::to_owned);
    noun.adjectives.splice(at..at, said);
}

/// The one adjective that alternatives of combat roles, or tapped and one, say together, as Divine Verdict's
/// "target attacking or blocking creature", and Tetsuo Umezawa's "target tapped or blocking
/// creature". `None` for any other alternatives.
pub(super) fn alternatives(filters: &[Filter]) -> Option<&'static str> {
    match filters {
        [Filter::Attacking, Filter::Blocking] => Some("attacking or blocking"),
        [Filter::Tapped, Filter::Blocking] => Some("tapped or blocking"),
        _ => None,
    }
}

/// Adds what an object did or what happened to it earlier in the turn or the combat: "that attacked
/// this turn". Nothing, of any other filter.
pub(super) fn add_history(noun: &mut Noun, filter: Filter) {
    let did = match filter {
        Filter::AttackedThisTurn => "that attacked this turn",
        Filter::BlockedThisTurn => "that blocked this turn",
        Filter::CouldHaveAttackedThisTurn => ", except for creatures that couldn't attack",
        Filter::AttackedOrBlockedSinceYourLastUpkeep => {
            "that attacked or blocked since your last upkeep"
        }
        Filter::AttackedThisCombat => "that attacked this combat",
        Filter::EnlistedThisCombat => "that enlisted a creature this combat",
        Filter::TurnedUpThisTurn => "that was turned face up this turn",
        Filter::DealtDamageByThis => "it has dealt damage to this game",
        Filter::DealtDamageToThisThisTurn => "that dealt damage to ~ this turn",
        Filter::WasBlockedThisTurn => "that was blocked this turn",
        Filter::AttackedDuringYourLastTurn => "that attacked during your last turn",
        Filter::AttackedDuringControllersLastTurn => {
            "that attacked during its controller's last turn"
        }
        Filter::TappedToPayForThis => "tapped this turn to pay for its abilities",
        Filter::BlockedOrBecameBlockedSinceYourLastUpkeep => {
            "that has blocked or been blocked since your last upkeep"
        }
        Filter::PhasedOutWithThis => "that has been phased out with ~",
        Filter::EnteredThisTurn => "that entered this turn",
        Filter::CastThisTurnByYou => "you cast this turn",
        Filter::CameUnderControlThisTurn => {
            "that its controller hasn't controlled continuously since the turn began"
        }
        Filter::EnteredSinceYourLastTurnEnded => "that entered since your last turn ended",
        Filter::EnteredUnderYouThisTurn => {
            "that entered the battlefield under your control this turn"
        }
        Filter::PutCounterOnThisTurn => "that you've put a counter on this turn",
        Filter::PutPlusOneCounterOnThisTurn => {
            "that you've put one or more +1/+1 counters on this turn"
        }
        Filter::PutIntoGraveyardThisCombat => "that was put into a graveyard this combat",
        Filter::DealtCombatDamageToYouThisTurn => "that dealt combat damage to you this turn",
        Filter::AttackedYouThisTurn => "that attacked you this turn",
        Filter::DealtDamageToYouThisTurn => "that dealt damage to you this turn",
        _ => return,
    };
    noun.suffix(did.to_owned());
}

/// Whom a creature attacks: "one of your opponents" of Oviya, Automech Artisan's "each creature
/// that's attacking one of your opponents" ([`Filter::AttackingPlayer`]).
pub(in crate::render) fn attacked(players: Players) -> &'static str {
    match players {
        Players::You => "you",
        Players::EachOpponent => "one of your opponents",
        Players::Enchanted => "enchanted player",
        Players::ThatPlayer => "them",
        Players::DefendingPlayer => "that player",
        // Only a static ability of a permanent that keeps choosing one says it (Triarch Stalker).
        Players::Chosen => "the last chosen player",
        Players::MostLife => "the player with the most life or tied for most life",
        _ => "a player",
    }
}

/// Whom or whose planeswalkers a creature attacks, after its noun: Roar of Resistance's
/// "creatures attacking your opponents and/or planeswalkers they control"
/// ([`Filter::AttackingPlayerOrPlaneswalkers`]).
pub(super) fn attacked_or_planeswalkers(players: Players) -> &'static str {
    match players {
        Players::EachOpponent => "attacking your opponents and/or planeswalkers they control",
        _ => "attacking a player or planeswalker",
    }
}

/// "That's attacking [players]" of one creature, and of several "attacking them" or "attacking
/// that player", as Within Range says of each opponent.
pub(super) fn add_attacked(noun: &mut Noun, players: Players) {
    let whom = attacked(players);
    let one = format!("that's attacking {whom}");
    if matches!(
        players,
        Players::ThatPlayer | Players::DefendingPlayer | Players::Chosen
    ) {
        noun.numbered_suffix(one, format!("attacking {whom}"));
    } else {
        noun.suffix(one);
    }
}

/// The side of a block a creature is on, before the other creature: "blocking or blocked by" of
/// Cromat's "target creature blocking or blocked by Cromat".
fn words(side: CombatSide) -> &'static str {
    match side {
        CombatSide::Blocking => "blocking",
        CombatSide::BlockedBy => "blocked by",
        CombatSide::Either => "blocking or blocked by",
    }
}

impl Ctx {
    /// Who protects a battle ([`Filter::ProtectedBy`]): "that player protects", "you protect". A
    /// clause about each opponent has named them, as Joyful Stormsculptor's "each opponent and each
    /// battle they protect" does.
    pub(super) fn protects(&mut self, players: Players) -> String {
        match players {
            Players::You => "you protect".to_owned(),
            Players::EachOpponent => "they protect".to_owned(),
            Players::EachPlayer => "a player protects".to_owned(),
            Players::ThatPlayer => "that player protects".to_owned(),
            other => format!("{} protects", self.player(other)),
        }
    }

    /// "Blocking it": the side of a block with `objects`. This object is "it" once the ability has
    /// named it: "whenever this creature becomes blocked, it deals 1 damage to each creature
    /// blocking it", but "destroy target creature blocking this creature".
    pub(super) fn in_block(&mut self, side: CombatSide, objects: Objects) -> String {
        let named = self.this_named.get()
            || (self.trigger).is_some_and(|trigger| matches!(trigger.subject, Subject::This));
        // An ability that is not triggered and only targets what blocks has not named this
        // object yet: "target green creature blocking this creature".
        let unnamed =
            side == CombatSide::Blocking && self.trigger.is_none() && self.targets.len() == 1;
        let with = if objects == Objects::This && named && !unnamed {
            "it".to_owned()
        } else {
            self.objects(objects)
        };
        // "Target creature it's blocking".
        if side == CombatSide::BlockedBy && with == "it" {
            return "it's blocking".to_owned();
        }
        format!("{} {with}", words(side))
    }

    /// "Each creature blocking it", the subject of what a resolving ability does to the creatures
    /// in a block, which Oracle text says one at a time. `None` for any other objects.
    pub(in crate::render) fn each_in_block(&mut self, objects: Objects) -> Option<String> {
        match objects {
            Objects::All { filter, .. } if filter.reads_block() => {
                Some(format!("each {}", self.one_of_counted(objects)))
            }
            _ => None,
        }
    }
}

/// "Two or more creatures are blocking it", from how many and "creatures blocking it", as an "as
/// long as" says it. `None` for a count of anything but blockers.
pub(in crate::render) fn are_blocking(
    many: &str,
    objects: Objects,
    things: &str,
) -> Option<String> {
    let Objects::All { filter, .. } = objects else {
        return None;
    };
    let (creatures, with) = things.split_once(" blocking ")?;
    (filter.reads_block()).then(|| format!("{many} {creatures} are blocking {with}"))
}

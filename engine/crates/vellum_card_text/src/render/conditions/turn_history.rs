//! Conditions that ask what happened earlier in the turn.

use crate::{Amount, ColorWords, Colors, Comparison, Condition, Filter, Objects, Players, Zone};

use super::super::filters::{Kind, Noun};
use super::super::words::{colors as color_names, how_many, list};
use super::Ctx;

impl Ctx {
    /// "You've cast both a creature spell and a noncreature spell this turn", "a Pirate and a
    /// Vehicle attacked this combat": two conditions of one kind said together.
    pub(super) fn both_cast(&mut self, conditions: &[Condition]) -> Option<String> {
        if let &[
            Condition::AttackedWithThisCombat(players, first),
            Condition::AttackedWithThisCombat(others, second),
        ] = conditions
            && players == others
        {
            return Some(self.attacked_this_combat(&[*first, *second], true));
        }
        let &[
            Condition::CastSpellThisTurn(players, first),
            Condition::CastSpellThisTurn(others, second),
        ] = conditions
        else {
            return None;
        };
        (players == Players::You && others == players).then(|| {
            let first = self.noun(*first, Kind::Spell).indefinite(Kind::Spell);
            let second = self.noun(*second, Kind::Spell).indefinite(Kind::Spell);
            format!("you've cast both {first} and {second} this turn")
        })
    }

    /// "Creatures you control have total toughness 10 or greater", or total power.
    pub(super) fn total_at_least(&mut self, stat: Amount, objects: Objects, n: u8) -> String {
        let what = self.objects(objects);
        // "Creatures you control have", not "all creatures you control have".
        let what = what.strip_prefix("all ").unwrap_or(&what);
        let stat = if matches!(stat, Amount::Power(_)) {
            "power"
        } else {
            "toughness"
        };
        format!("{what} have total {stat} {n} or greater")
    }

    /// A cast of any spell of one of the supplied colors this turn.
    pub(super) fn cast_spell_of_color(
        &mut self,
        players: Players,
        colors: Colors,
        positive: bool,
    ) -> String {
        let (who, verb) = self.has_cast(players, positive);
        let colors = color_names(ColorWords::new(colors).read(&self.words));
        format!(
            "{who} {verb} cast a {} spell this turn",
            list(&colors, "or")
        )
    }

    /// "[You've|You haven't|An opponent has] cast a spell [filter] this turn"
    /// ([`crate::Condition::CastSpellThisTurn`]).
    pub(super) fn cast_spell_this_turn(
        &mut self,
        players: Players,
        filter: Filter,
        positive: bool,
    ) -> String {
        let (who, verb) = self.has_cast(players, positive);
        let has_cast = if (players, positive) == (Players::You, true) {
            "you've".to_owned()
        } else {
            format!("{who} {verb}")
        };
        let spell = self.noun(filter, Kind::Spell).indefinite(Kind::Spell);
        format!("{has_cast} cast {spell} this turn")
    }

    /// "[You|an opponent] attacked with a [filter] this turn", "you didn't attack with a [filter]
    /// this turn" ([`crate::Condition::AttackedWith`]).
    pub(super) fn attacked_with(
        &mut self,
        players: Players,
        filter: Filter,
        positive: bool,
    ) -> String {
        let (who, _) = self.has_cast(players, positive);
        // "No opponent attacked": the subject says the negative, as in "no opponent has cast".
        let verb = if positive || who.starts_with("no ") {
            "attacked"
        } else {
            "didn't attack"
        };
        let creature = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("{who} {verb} with {creature} this turn")
    }

    /// "[A filter] and [a filter] attacked this combat"
    /// ([`crate::Condition::AttackedWithThisCombat`]). Oracle text leaves out whose attack it
    /// was, which the trigger has just said ("whenever you attack").
    pub(super) fn attacked_this_combat(&mut self, filters: &[Filter], positive: bool) -> String {
        let creatures: Vec<String> = filters
            .iter()
            .map(|&filter| {
                self.noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent)
            })
            .collect();
        let verb = if positive {
            "attacked"
        } else {
            "didn't attack"
        };
        format!("{} {verb} this combat", list(&creatures, "and"))
    }

    /// What some creature, or another source, did this turn: dealt a player combat damage, or
    /// crewed this Vehicle ("an Assassin crewed it this turn").
    pub(super) fn done_by_a_creature(&mut self, condition: Condition, positive: bool) -> String {
        if let Condition::DealtCombatDamageBy { players, sources } = condition {
            return self.dealt_combat_damage_by(players, *sources, positive);
        }
        if let Condition::DealtCombatDamageWith { players, sources } = condition {
            return self.dealt_combat_damage_with(players, *sources, positive);
        }
        let Condition::CrewedThisTurnBy(filter) = condition else {
            unreachable!("the caller passes these three conditions alone")
        };
        let noun = self.noun(*filter, Kind::Permanent);
        let who = if positive {
            noun.indefinite(Kind::Permanent)
        } else {
            format!("no {}", noun.singular(Kind::Permanent))
        };
        format!("{who} crewed it this turn")
    }

    /// "[An opponent|No opponent] was dealt combat damage by a [filter] this turn"
    /// ([`crate::Condition::DealtCombatDamageBy`]).
    pub(super) fn dealt_combat_damage_by(
        &mut self,
        players: Players,
        sources: Filter,
        positive: bool,
    ) -> String {
        let (who, _) = self.has_cast(players, positive);
        let verb = match (players == Players::You, positive || who.starts_with("no ")) {
            (true, true) => "were",
            (true, false) => "weren't",
            (false, true) => "was",
            (false, false) => "wasn't",
        };
        let source = self
            .noun(sources, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("{who} {verb} dealt combat damage by {source} this turn")
    }

    /// "[You|An opponent] dealt combat damage to a player this turn with a [filter]"
    /// ([`crate::Condition::DealtCombatDamageWith`]).
    pub(super) fn dealt_combat_damage_with(
        &mut self,
        players: Players,
        sources: Filter,
        positive: bool,
    ) -> String {
        let (who, _) = self.has_cast(players, positive);
        let verb = if positive || who.starts_with("no ") {
            "dealt"
        } else {
            "didn't deal"
        };
        let source = self
            .noun(sources, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("{who} {verb} combat damage to a player this turn with {source}")
    }

    /// "A Bird entered the battlefield under your control this turn", "another creature
    /// entered ..." ([`crate::Condition::EnteredThisTurnUnder`]).
    pub(super) fn entered_under(
        &mut self,
        players: Players,
        filter: Filter,
        another: bool,
        positive: bool,
    ) -> String {
        let noun = self.noun(filter, Kind::Permanent);
        let what = match (positive, another) {
            (true, false) => noun.indefinite(Kind::Permanent),
            (true, true) => format!("another {}", noun.singular(Kind::Permanent)),
            (false, false) => format!("no {}", noun.singular(Kind::Permanent)),
            (false, true) => format!("no other {}", noun.singular(Kind::Permanent)),
        };
        let whose = self.possessive(players);
        format!("{what} entered the battlefield under {whose} control this turn")
    }

    /// "Three or more creature cards were put into graveyards from anywhere this turn", "a creature
    /// card was put into your graveyard from anywhere this turn": a
    /// [`crate::Tally::PutIntoGraveyard`] of the players, the filter and the zone given, compared
    /// with `n`.
    pub(super) fn put_there_this_turn(
        &mut self,
        (players, filter, from): (Players, Filter, Option<Zone>),
        when: &str,
        comparison: Comparison,
        n: u8,
    ) -> String {
        let (noun, kind) = self.buried(filter);
        let (what, were) = match (comparison, n) {
            (Comparison::AtLeast, 1) | (Comparison::MoreThan, 0) => (noun.indefinite(kind), "was"),
            (Comparison::Equal | Comparison::AtMost, 0) | (Comparison::LessThan, 1) => {
                (format!("no {}", noun.plural(kind)), "were")
            }
            _ => (
                format!("{} {}", how_many(comparison, n), noun.some_of_each(kind)),
                "were",
            ),
        };
        // "A permanent with an oil counter on it was put into a graveyard this turn": a permanent
        // is on the battlefield, so the text need not say where it came from.
        if players == Players::EachPlayer && were == "was" && from == Some(Zone::Battlefield) {
            return format!("{what} was put into a graveyard {when}");
        }
        let into = self.graveyards_of(players);
        format!(
            "{what} {were} put into {into} from {} {when}",
            from_where(from)
        )
    }

    /// What a [`crate::Tally::PutIntoGraveyard`] counts: cards, where the filter leaves out tokens,
    /// or else permanents, tokens among them.
    pub(in crate::render) fn buried(&mut self, filter: Filter) -> (Noun, Kind) {
        let mut noun = self.noun(filter, Kind::Permanent);
        let kind = if noun.take_nontoken() {
            Kind::Card(None)
        } else {
            Kind::Permanent
        };
        (noun, kind)
    }

    /// "Graveyards", "your graveyard", "that player's graveyard".
    pub(in crate::render) fn graveyards_of(&mut self, players: Players) -> String {
        if players == Players::EachPlayer {
            "graveyards".to_owned()
        } else {
            format!("{} graveyard", self.possessive(players))
        }
    }

    /// "You've sacrificed a Food this turn" ([`crate::Condition::SacrificedThisTurn`]).
    pub(super) fn sacrificed_this_turn(
        &mut self,
        players: Players,
        filter: Filter,
        positive: bool,
    ) -> String {
        let has = if (players, positive) == (Players::You, true) {
            "you've".to_owned()
        } else {
            let (who, verb) = self.has_cast(players, positive);
            format!("{who} {verb}")
        };
        let what = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("{has} sacrificed {what} this turn")
    }

    /// "A non-Zombie creature died this turn" ([`crate::Condition::CreatureDiedThisTurn`]).
    pub(super) fn creature_died(&mut self, filter: Filter, positive: bool) -> String {
        let noun = self.noun(filter, Kind::Permanent);
        let what = if positive {
            noun.indefinite(Kind::Permanent)
        } else {
            format!("no {}", noun.singular(Kind::Permanent))
        };
        format!("{what} died this turn")
    }

    /// "Two cards that share a card type were milled this way"
    /// ([`crate::Condition::ShareCardType`]).
    pub(super) fn share_card_type(&mut self, objects: Objects, positive: bool) -> String {
        let two = if positive { "two" } else { "no two" };
        match self.done_this_way {
            Some(done) if objects == Objects::Those => {
                format!("{two} cards that share a card type were {done} this way")
            }
            _ => format!("{two} of {} share a card type", self.objects(objects)),
        }
    }

    /// "It's the first instant spell, the first sorcery spell, or the first Otter spell other
    /// than [this] you've cast this turn" ([`crate::Condition::FirstCastThisTurn`]).
    pub(super) fn first_cast(
        &mut self,
        filters: &[Filter],
        besides_this: bool,
        positive: bool,
    ) -> String {
        let mut each: Vec<String> = filters
            .iter()
            .map(|&filter| {
                let spell = self.noun(filter, Kind::Spell).singular(Kind::Spell);
                format!("the first {spell}")
            })
            .collect();
        if besides_this && let Some(last) = each.last_mut() {
            last.push_str(" other than ");
            last.push_str(&self.this);
        }
        let it = if positive { "it's" } else { "it isn't" };
        format!("{it} {} you've cast this turn", list(&each, "or"))
    }

    /// "You controlled a Mount as you cast this spell" ([`crate::Condition::AsCast`]): the
    /// condition in the past tense, and when it was asked.
    pub(super) fn as_cast(&mut self, condition: Condition, positive: bool) -> String {
        let then = if positive {
            self.condition(condition)
        } else {
            self.negated(condition)
        };
        let then = [
            ("you control ", "you controlled "),
            ("you don't control ", "you didn't control "),
        ]
        .into_iter()
        .find_map(|(now, past)| Some(format!("{past}{}", then.strip_prefix(now)?)))
        .unwrap_or(then);
        format!("{then} as you cast this spell")
    }

    /// Who cast something and the verb before "cast": "an opponent" and "has", "you" and
    /// "haven't".
    fn has_cast(&mut self, players: Players, positive: bool) -> (String, &'static str) {
        match players {
            Players::EachOpponent if positive => ("an opponent".to_owned(), "has"),
            Players::EachOpponent => ("no opponent".to_owned(), "has"),
            Players::EachPlayer if positive => ("a player".to_owned(), "has"),
            Players::EachPlayer => ("no player".to_owned(), "has"),
            Players::You if positive => (self.player(players), "have"),
            Players::You => (self.player(players), "haven't"),
            other @ (Players::Target(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::Unable
            | Players::Unpaid
            | Players::DealtCombatDamageByThisThisTurn
            | Players::OpponentsWhoAttackedYou
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife) => (self.player(other), if positive { "has" } else { "hasn't" }),
        }
    }
}

/// The zone a spell was cast from, as "if you cast it from your hand" says it.
pub(super) const fn cast_zone(zone: Zone) -> &'static str {
    match zone {
        Zone::Hand => "your hand",
        Zone::Graveyard => "your graveyard",
        Zone::Library => "your library",
        Zone::Command => "the command zone",
        Zone::Exile => "exile",
        Zone::Battlefield | Zone::Stack | Zone::Nowhere | Zone::Merged => "another zone",
    }
}

/// "Anywhere", "the battlefield", "a library": where a card put into a graveyard came from.
pub(in crate::render) const fn from_where(from: Option<Zone>) -> &'static str {
    match from {
        None | Some(Zone::Nowhere | Zone::Merged) => "anywhere",
        Some(Zone::Battlefield) => "the battlefield",
        Some(Zone::Stack) => "the stack",
        Some(Zone::Library) => "a library",
        Some(Zone::Hand) => "a hand",
        Some(Zone::Graveyard) => "a graveyard",
        Some(Zone::Exile) => "exile",
        Some(Zone::Command) => "the command zone",
    }
}

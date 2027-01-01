//! Conditions that ask what happened earlier in the turn.

use crate::{
    Amount, CastingKind, CastingOption, ColorWords, Colors, Comparison, Condition, CostPart,
    Filter, Objects, Players, Span, Tally, Zone,
};

use super::super::filters::Kind;
use super::super::words::{colors as color_names, list, number, ordinal};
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
        if let Condition::All(parts) = Condition::WAS_CAST_THIS_TURN
            && parts == conditions
        {
            return Some(format!(
                "{} was cast this turn",
                self.objects(Objects::This)
            ));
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

    /// "[You|an opponent] attacked with three or more [filter] this turn"
    /// ([`crate::Condition::AttackedWithAtLeast`]) and "[you|an opponent] put a counter on a
    /// [filter] this turn" ([`crate::Condition::PutCounterOnThisTurn`]).
    pub(super) fn done_this_turn(&mut self, condition: Condition, positive: bool) -> String {
        let (players, did, didnt, what) = match condition {
            Condition::AttackedWithAtLeast(players, filter, least) => {
                let creatures = self.noun(*filter, Kind::Permanent).plural(Kind::Permanent);
                let what = format!("with {} or more {creatures}", number(least));
                (players, "attacked", "didn't attack", what)
            }
            Condition::PutCounterOnThisTurn(players, filter) => {
                let permanent = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let what = format!("a counter on {permanent}");
                (players, "put", "didn't put", what)
            }
            _ => unreachable!("the caller passes these two conditions alone"),
        };
        let (who, _) = self.has_cast(players, positive);
        let verb = if positive || who.starts_with("no ") {
            did
        } else {
            didnt
        };
        format!("{who} {verb} {what} this turn")
    }

    /// "[You|an opponent] attacked with this creature this turn"
    /// ([`crate::Condition::AttackedWithThis`]).
    pub(super) fn attacked_with_this(&mut self, players: Players, positive: bool) -> String {
        let (who, _) = self.has_cast(players, positive);
        let verb = if positive || who.starts_with("no ") {
            "attacked"
        } else {
            "didn't attack"
        };
        let this = self.objects(crate::Objects::This);
        format!("{who} {verb} with {this} this turn")
    }

    /// "[You|an opponent] attacked with creatures with total power [n] or greater this combat"
    /// ([`crate::Condition::AttackedWithTotalPower`]).
    pub(super) fn attacked_with_power(
        &mut self,
        players: Players,
        least: u8,
        positive: bool,
    ) -> String {
        let (who, _) = self.has_cast(players, positive);
        let verb = if positive || who.starts_with("no ") {
            "attacked"
        } else {
            "didn't attack"
        };
        format!("{who} {verb} with creatures with total power {least} or greater this combat")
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
            let source = self.damaging_source(*sources);
            return self.dealt_combat_damage_by(players, &source, positive);
        }
        if let Condition::DealtCombatDamageByThis(players) = condition {
            let source = self.objects(Objects::This);
            if players == Players::EachPlayer {
                let dealt = if positive { "dealt" } else { "didn't deal" };
                return format!("{source} {dealt} combat damage to a player this turn");
            }
            return self.dealt_combat_damage_by(players, &source, positive);
        }
        if let Condition::DealtCombatDamageWith { players, sources } = condition {
            return self.dealt_combat_damage_with(players, *sources, positive);
        }
        if condition == Condition::DealtCombatDamageWithTypeOfThis {
            let dealt = if positive { "dealt" } else { "didn't deal" };
            return format!(
                "you {dealt} combat damage to a player this turn with a source that shares a \
                 creature type with {}",
                self.this
            );
        }
        let Condition::CrewedThisTurnBy(filter) = condition else {
            unreachable!("the caller passes these five conditions alone")
        };
        let noun = self.noun(*filter, Kind::Permanent);
        let who = if positive {
            noun.indefinite(Kind::Permanent)
        } else {
            format!("no {}", noun.singular(Kind::Permanent))
        };
        format!("{who} crewed it this turn")
    }

    /// "[Players] were dealt combat damage by this creature or a [filter] this turn": either of two
    /// sources, of the same players.
    pub(super) fn dealt_by_this_or(&mut self, conditions: &[Condition]) -> Option<String> {
        let &[
            Condition::DealtCombatDamageByThis(players),
            Condition::DealtCombatDamageBy {
                players: others,
                sources,
            },
        ] = conditions
        else {
            return None;
        };
        if players != others {
            return None;
        }
        let this = self.objects(Objects::This);
        let source = format!("{this} or {}", self.damaging_source(*sources));
        Some(self.dealt_combat_damage_by(players, &source, true))
    }

    /// "A Dragon", of a source of combat damage.
    fn damaging_source(&mut self, sources: Filter) -> String {
        self.noun(sources, Kind::Permanent)
            .indefinite(Kind::Permanent)
    }

    /// "[An opponent|No opponent] was dealt combat damage by [source] this turn"
    /// ([`crate::Condition::DealtCombatDamageBy`],
    /// [`crate::Condition::DealtCombatDamageByThis`]).
    pub(super) fn dealt_combat_damage_by(
        &mut self,
        players: Players,
        source: &str,
        positive: bool,
    ) -> String {
        let (who, _) = self.has_cast(players, positive);
        let verb = match (players == Players::You, positive || who.starts_with("no ")) {
            (true, true) => "were",
            (true, false) => "weren't",
            (false, true) => "was",
            (false, false) => "wasn't",
        };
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
    /// entered ..." ([`crate::Condition::EnteredThisTurnUnder`]). Of opponents it asks whether
    /// any one of them had it, so it is said of "an opponent".
    pub(super) fn entered_under(
        &mut self,
        players: Players,
        filter: Filter,
        another: bool,
        positive: bool,
    ) -> String {
        let noun = self.noun(filter, Kind::Permanent);
        if players == Players::EachOpponent {
            let who = if positive {
                "an opponent"
            } else {
                "no opponent"
            };
            let what = if another {
                format!("another {}", noun.singular(Kind::Permanent))
            } else {
                noun.indefinite(Kind::Permanent)
            };
            return format!("{who} had {what} enter the battlefield under their control this turn");
        }
        let what = match (positive, another) {
            (true, false) => noun.indefinite(Kind::Permanent),
            (true, true) => format!("another {}", noun.singular(Kind::Permanent)),
            (false, false) => format!("no {}", noun.singular(Kind::Permanent)),
            (false, true) => format!("no other {}", noun.singular(Kind::Permanent)),
        };
        let whose = self.possessive(players);
        format!("{what} entered the battlefield under {whose} control this turn")
    }

    /// "You had another creature enter the battlefield under your control last turn"
    /// ([`crate::Condition::EnteredLastTurnUnder`]).
    pub(super) fn had_enter_last_turn(
        &mut self,
        players: Players,
        filter: Filter,
        another: bool,
        positive: bool,
    ) -> String {
        let (who, _) = self.has_cast(players, positive);
        let had = if positive || who.starts_with("no ") {
            "had"
        } else {
            "didn't have"
        };
        let noun = self.noun(filter, Kind::Permanent);
        let what = if another {
            format!("another {}", noun.singular(Kind::Permanent))
        } else {
            noun.indefinite(Kind::Permanent)
        };
        let whose = self.possessive(players);
        format!("{who} {had} {what} enter the battlefield under {whose} control last turn")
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

    /// "A creature or planeswalker an opponent controlled was dealt excess damage this turn"
    /// ([`crate::Condition::DealtExcessDamage`]).
    pub(super) fn dealt_excess_this_turn(&mut self, players: Players, positive: bool) -> String {
        let (who, _) = self.has_cast(players, true);
        let what = if positive { "a" } else { "no" };
        format!(
            "{what} creature or planeswalker {who} controlled was dealt excess damage this turn"
        )
    }

    /// Which turns a player has begun this game ([`crate::Condition::TurnsBegun`]): "you haven't
    /// begun an extra turn this game" ([`crate::Condition::BegunExtraTurnThisGame`]).
    pub(super) fn turns_taken(&mut self, condition: Condition, positive: bool) -> String {
        if let Condition::TurnsBegun(players, comparison, n) = condition {
            return self.turns_begun(players, comparison, n, positive);
        }
        let Condition::BegunExtraTurnThisGame(players) = condition else {
            unreachable!("a condition that asks which turns a player has begun")
        };
        let (who, have) = self.has_cast(players, positive);
        format!("{who} {have} begun an extra turn this game")
    }

    /// Whether objects have a card type or a color in common ([`crate::Condition::ShareCardType`],
    /// [`crate::Condition::AllShareCardType`], [`crate::Condition::ShareColor`]).
    pub(super) fn sharing(&mut self, condition: Condition, positive: bool) -> String {
        if let Condition::ShareCardType(objects) = condition {
            self.share_card_type(objects, positive)
        } else if let Condition::ShareColor(objects) = condition {
            self.share_color(objects, positive)
        } else if let Condition::SameColors(objects) = condition {
            let either = if positive { "neither" } else { "either" };
            let are = self.objects(objects);
            format!("{either} of {are} is a color another isn't")
        } else if let Condition::AllShareCardType(objects) = condition {
            let all = if positive { "all" } else { "not all" };
            format!("{all} {} share a card type", self.objects(objects))
        } else {
            unreachable!("a condition that asks what objects share")
        }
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

    /// "Two cards that share a color were milled this way"
    /// ([`crate::Condition::ShareColor`]).
    pub(super) fn share_color(&mut self, objects: Objects, positive: bool) -> String {
        let two = if positive { "two" } else { "no two" };
        match self.done_this_way {
            Some(done) if objects == Objects::Those => {
                format!("{two} cards that share a color were {done} this way")
            }
            _ => format!("{two} of {} share a color", self.objects(objects)),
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
    /// condition in the past tense, and when it was asked. A permanent asks "if you cast it during
    /// your main phase", and "if it was the second spell you cast this turn", whose count holds the
    /// spell itself.
    pub(super) fn as_cast(&mut self, condition: Condition, positive: bool) -> String {
        if let Condition::During { turn, point } = condition {
            let cast = if positive { "cast" } else { "didn't cast" };
            let it = if self.is_a_spell() {
                "this spell"
            } else {
                "it"
            };
            return format!("you {cast} {it} {}", self.during(turn, point));
        }
        if let Condition::Compare(
            Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
            Comparison::Equal,
            Amount::Fixed(n),
        ) = condition
            && !self.is_a_spell()
        {
            let was = if positive { "was" } else { "wasn't" };
            return format!("it {was} the {} spell you cast this turn", ordinal(n));
        }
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

    /// "You revealed a Dragon card or controlled a Dragon as you cast this spell": whether the
    /// face's optional cost of a card revealed from hand was paid, or a permanent was controlled
    /// as the spell became cast, said in one clause. `None` where the optional cost is another
    /// one, which keeps its own words.
    pub(super) fn revealed_or_controlled(&mut self, conditions: &[Condition]) -> Option<String> {
        let &[
            Condition::Paid(CastingKind::Additional),
            Condition::AsCast(&asked),
        ] = conditions
        else {
            return None;
        };
        let revealed = (self.face?.casting.iter()).find_map(|option| {
            if let CastingOption::Additional {
                parts:
                    [
                        CostPart::Choose(
                            hand @ Objects::All {
                                zone: Zone::Hand, ..
                            },
                        ),
                    ],
                ..
            } = option
            {
                Some(**hand)
            } else {
                None
            }
        })?;
        let revealed = self.choosable(revealed)?;
        let card = revealed
            .strip_prefix("reveal ")?
            .strip_suffix(" from your hand")?;
        let controlled = self.as_cast(asked, true);
        let controlled = controlled.strip_prefix("you ")?;
        controlled
            .starts_with("controlled ")
            .then(|| format!("you revealed {card} or {controlled}"))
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
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)) => (self.player(other), if positive { "has" } else { "hasn't" }),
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
        Zone::Ante => "the ante",
        Zone::Exile => "exile",
        Zone::Outside => "outside the game",
        Zone::Battlefield | Zone::Stack | Zone::Nowhere | Zone::Merged => "another zone",
    }
}

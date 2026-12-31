//! What a player chooses that is no object ([`Effect::ChooseValue`]), and tapping.
//!
//! [`Effect::ChooseValue`]: crate::Effect::ChooseValue

use super::Ctx;
use crate::ChosenKind;
use crate::PerPlayer;
use crate::Types;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::render::filters::Kind;

impl Ctx {
    /// A choice of a value, noting a type that an instant, sorcery or triggered ability
    /// chose, which it then calls
    /// "that type".
    pub(super) fn choose_value_noting_type(
        &mut self,
        player: Players,
        kind: ChosenKind,
        among: Option<&Filter>,
    ) -> String {
        self.chose = Some(kind);
        self.chose_type = kind == ChosenKind::CreatureType
            && (self.trigger.is_some()
                || self.face.is_some_and(crate::Face::is_instant_or_sorcery));
        self.choose_value(player, kind, among)
    }

    /// "Choose a color", or a value among those a filter accepts.
    pub(super) fn choose_value(
        &mut self,
        player: Players,
        kind: ChosenKind,
        among: Option<&Filter>,
    ) -> String {
        let what = match (kind, among) {
            (_, None) => crate::render::chosen::kind(kind),
            // "Choose a permanent type".
            (ChosenKind::CardType, Some(&Filter::Types(types))) if types == Types::PERMANENT => {
                "a permanent type".to_owned()
            }
            // "Choose artifact or enchantment".
            (ChosenKind::CardType, Some(&Filter::Types(types))) => {
                crate::render::words::types(types).join(" or ")
            }
            (ChosenKind::CardType, Some(&Filter::Not(&Filter::Types(types)))) => {
                let left_out = crate::render::words::types(types).join(" or ");
                format!("a card type other than {left_out}")
            }
            // "Choose a creature type other than Wall".
            (ChosenKind::CreatureType, Some(&Filter::Not(&Filter::SubtypeWord(word)))) => {
                format!("a creature type other than {}", word.printed().name())
            }
            // "Choose a nonland card name", as Cabal Therapy says.
            // "Choose a player with the most life or tied for most life".
            (ChosenKind::Player, Some(&Filter::Whose(&Players::MostLife))) => {
                "a player with the most life or tied for most life".to_owned()
            }
            (ChosenKind::Player, Some(&Filter::Whose(&Players::EachOther(&Players::You)))) => {
                "another player".to_owned()
            }
            (ChosenKind::Player, Some(&Filter::Whose(&Players::EachOpponent))) => {
                "an opponent".to_owned()
            }
            (_, Some(among)) => {
                let kind = Kind::Card(None);
                format!("{} name", self.noun(*among, kind).indefinite(kind))
            }
        };
        self.clause(player, ("choose", "chooses"), |_| what)
    }

    /// "For each opponent, ", "for each player, ", "for each opponent who has three or more
    /// poison counters as you cast this spell, " or "for each graveyard with an instant or sorcery
    /// card in it, ", which leads the sentence of an instruction on one target for each of them;
    /// nothing for any other objects.
    pub(in crate::render) fn per_lead(&mut self, objects: Objects) -> String {
        let Objects::Target(spec) = objects else {
            return String::new();
        };
        let Some(&spec) = self.targets.get(spec.index()) else {
            return String::new();
        };
        match spec.per {
            PerPlayer::Opponent => "for each opponent, ".to_owned(),
            PerPlayer::All => "for each player, ".to_owned(),
            PerPlayer::PoisonedOpponents(least) => format!(
                "for each opponent who has {} or more poison counters as you cast {}, ",
                crate::render::words::number(least),
                self.this
            ),
            PerPlayer::Graveyard => {
                let kind = Kind::Card(None);
                let card = self.noun(spec.filter, kind).indefinite(kind);
                format!("for each graveyard with {card} in it, ")
            }
            PerPlayer::No => String::new(),
        }
    }

    pub(in crate::render) fn tap(&mut self, objects: Objects) -> String {
        if self.dealt_damage_this_way && creatures_of_those(objects) {
            return "tap each creature dealt damage this way".to_owned();
        }
        // "Tap each creature an opponent controls with the same power and/or same toughness as this
        // creature": each is compared by itself.
        if let Objects::All {
            zone: crate::Zone::Battlefield,
            filter: filter @ Filter::All(parts),
        } = objects
            && (parts.iter()).any(|part| matches!(part, Filter::SharesOneOf(_, Objects::This)))
        {
            let permanent = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
            return format!("tap each {permanent}");
        }
        let lead = self.per_lead(objects);
        format!("{lead}tap {}", self.moved(objects))
    }
}

/// Whether `objects` are the creatures among those the instruction before acted on: after one
/// that dealt damage they are "each creature dealt damage this way".
pub(in crate::render) fn creatures_of_those(objects: Objects) -> bool {
    matches!(objects, Objects::Matching(&Objects::Those, filter)
        if filter == Filter::Types(Types::CREATURE))
}

/// "Put X +1/+1 counters on each of them", of several just named.
pub(super) fn on_each_of(objects: Objects, mut said: Vec<String>) -> Vec<String> {
    if objects == Objects::Those {
        for clause in &mut said {
            // A card that records its word for them wraps that word in marks.
            let plain = super::super::named::unmarked(clause);
            if plain.ends_with(" on them")
                && let Some((before, them)) = clause.rsplit_once(" on ")
            {
                *clause = format!("{before} on each of {them}");
            } else {
                *clause = clause.replace(" on them for every ", " on each of them for every ");
            }
        }
    }
    said
}

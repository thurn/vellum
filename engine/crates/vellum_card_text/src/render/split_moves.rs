//! A move that a condition changes: Oracle text says the move once and then what the condition
//! changes.

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::Found;
use crate::effect::{Amount, Effect, Objects, Players, PutOnto};
use crate::filter::Filter;

impl Ctx {
    /// "Shuffle this card into its owner's library", or "choose target artifact or
    /// enchantment. Its owner shuffles it into their library" of a card that says so.
    pub(super) fn shuffle_into_owners(&mut self, cards: Objects) -> Vec<String> {
        // "For each player, choose target permanent that player controls. Those permanents'
        // owners shuffle them into their libraries."
        if let Objects::Target(n) = cards
            && let Some(&spec) = (self.targets.get(n.index())).filter(|spec| spec.one_each())
            && spec.kind == crate::TargetKind::Permanent
        {
            let lead = self.per_lead(cards);
            let chosen = self.target_phrase(spec);
            let things = (self.noun(Filter::Any, Kind::Permanent)).plural(Kind::Permanent);
            self.other_subject = true;
            return vec![
                format!("{lead}choose {chosen}"),
                format!("those {things}' owners shuffle them into their libraries"),
            ];
        }
        if let Objects::Target(spec) = cards
            && (self.wording).is_some_and(|wording| wording.names_owner_shuffling())
            && (self.targets.get(spec.index()))
                .is_some_and(|target| target.kind == crate::TargetKind::Permanent)
        {
            let what = self.objects(cards);
            self.other_subject = true;
            let shuffles = "its owner shuffles it into their library".to_owned();
            return if what == "it" {
                vec![shuffles]
            } else {
                vec![format!("choose {what}"), shuffles]
            };
        }
        // A card's own triggered ability that works from the graveyard has already named the
        // card in its trigger, so the effect says "it" (Dread: "When Dread is put into a
        // graveyard from anywhere, shuffle it into its owner's library").
        let card = if cards == Objects::This && self.in_graveyard {
            self.naming(cards, "it".to_owned())
        } else {
            self.objects(cards)
        };
        let into = if matches!(cards, Objects::And(..)) {
            "their owners' libraries"
        } else {
            "its owner's library"
        };
        vec![format!("shuffle {card} into {into}")]
    }

    /// "Your hand, your graveyard, and all permanents you own", of objects of three zones that are
    /// shuffled together, `whose` being "your", or any other `cards` as they are said elsewhere.
    pub(super) fn hand_graveyard_and(&mut self, whose: &str, cards: Objects) -> String {
        if let Objects::And(
            Objects::And(
                Objects::InZoneOf {
                    zone: crate::Zone::Hand,
                    filter: Filter::Any,
                    ..
                },
                Objects::InZoneOf {
                    zone: crate::Zone::Graveyard,
                    filter: Filter::Any,
                    ..
                },
            ),
            permanents,
        ) = cards
        {
            let permanents = self.objects(*permanents);
            return format!("{whose} hand, {whose} graveyard, and {permanents}");
        }
        self.objects(cards)
    }

    /// "You may search your library for an artifact card, reveal it, then shuffle. Put that
    /// card into your hand if you control an Assassin. Otherwise, put that card on top of your
    /// library.": an offer of one of two searches that differ only in where the card goes.
    pub(super) fn may_search_then_place(&mut self, effect: &Effect) -> Option<Vec<String>> {
        let &Effect::If {
            condition,
            then:
                &Effect::Search {
                    player: Players::You,
                    filter,
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                },
            otherwise:
                Some(&Effect::Search {
                    player: Players::You,
                    filter: same_filter,
                    count: Amount::Fixed(1),
                    found: Found::RevealOnTopAfterShuffle,
                }),
        } = effect
        else {
            return None;
        };
        if filter != same_filter {
            return None;
        }
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(filter, kind).singular(kind));
        let condition = self.condition(condition);
        Some(vec![
            format!("you may search your library for {card}, reveal it, then shuffle"),
            format!("put that card into your hand if {condition}"),
            "otherwise, put that card on top of your library".to_owned(),
        ])
    }

    /// "Return target historic permanent card from your graveyard to the battlefield. It
    /// enters with two additional +1/+1 counters on it if it's a creature.": one target put
    /// onto the battlefield, with counters only if it enters as a creature
    /// ([`PutOnto::counters_if`]).
    pub(super) fn additional_counters_if(&mut self, onto: &PutOnto) -> Option<Vec<String>> {
        let types = onto.counters_if?;
        // "It" is one target.
        let Objects::Target(spec) = onto.objects else {
            return None;
        };
        if self.target_is_plural(spec) {
            return None;
        }
        let counters = self.arrival_counters(onto.counters);
        let (number, kind) = counters.split_once(' ')?;
        let number = if number == "a" { "an" } else { number };
        let returned = self.put_onto(&PutOnto {
            counters: &[],
            counters_if: None,
            ..*onto
        });
        let noun = self.noun(Filter::Types(types), Kind::Permanent);
        let noun = noun.indefinite(Kind::Permanent);
        Some(vec![
            returned,
            format!("it enters with {number} additional {kind} on it if it's {noun}"),
        ])
    }

    /// "Put one, two, or three target creature cards from graveyards onto the battlefield under
    /// your control. Each of them enters with an additional -1/-1 counter on it.": several target
    /// graveyard cards put onto the battlefield with counters.
    pub(super) fn enters_with_additional_each(&mut self, onto: &PutOnto) -> Option<Vec<String>> {
        if onto.counters.is_empty()
            || onto.counters_if.is_some()
            || onto.attacking.is_some()
            || !onto.changed.is_empty()
        {
            return None;
        }
        let Objects::Target(spec) = onto.objects else {
            return None;
        };
        if !self.target_is_plural(spec)
            || !self
                .targets
                .get(spec.index())
                .is_some_and(|target| target.kind == crate::TargetKind::GraveyardCard)
        {
            return None;
        }
        let counters = self.arrival_counters(onto.counters);
        let (number, kind) = counters.split_once(' ')?;
        let number = if number == "a" { "an" } else { number };
        let returned = self.put_onto(&PutOnto {
            counters: &[],
            ..*onto
        });
        Some(vec![
            returned,
            format!("each of them enters with {number} additional {kind} on it"),
        ])
    }
}

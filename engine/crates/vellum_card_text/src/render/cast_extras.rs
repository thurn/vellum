//! What the terms of a cast permission add beside the offer itself.

use super::Ctx;
use super::filters::Kind;
use crate::ability::Ability;
use crate::effect::{Amount, CastTerms, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{Duration, Span, Tally};

/// How many spells a permission allows, where neither [`Ctx::one_from_among_them`] nor
/// [`Ctx::so_many_of_them`] says it. No card
/// says a limit so yet, so the words are Vellum's own.
pub(super) fn limited(terms: CastTerms) -> Option<String> {
    let most = super::words::number(terms.max_casts.filter(|_| !terms.played)?);
    Some(format!(
        "no more than {most} of those cards may be cast this way"
    ))
}

/// Whether the permission changes how a land or a permanent spell enters.
pub(super) fn entering_tapped(terms: CastTerms, several: bool) -> Option<String> {
    match (terms.permanents_tapped, terms.lands_tapped, several) {
        (true, _, false) => Some("if you do, it enters tapped".to_owned()),
        (true, _, true) => Some("each permanent played this way enters tapped".to_owned()),
        (false, true, _) => Some("each land played this way enters tapped".to_owned()),
        (false, false, _) => None,
    }
}

/// "Copy that card and you may cast the copy. That copy costs {2} less to cast", of the card a
/// trigger is about, where `terms` say nothing else.
pub(super) fn cheaper_copy(
    player: Players,
    card: Objects,
    terms: CastTerms,
    free_below: Option<Amount>,
) -> Option<Vec<String>> {
    let less = terms.costs_less;
    let said = player == Players::You
        && card == Objects::TriggeredOn
        && free_below.is_none()
        && less > 0
        && terms == CastTerms::PLAIN.costing_less(less);
    said.then(|| {
        vec![
            "copy that card and you may cast the copy".to_owned(),
            format!("that copy costs {{{less}}} less to cast"),
        ]
    })
}

impl Ctx {
    /// Permissions whose wording differs from the general `permit_cast` form:
    /// - "You may play that card this turn" after milling one card (`permit_milled_this_turn`).
    /// - "For each of those cards, its owner may play it until the end of their next turn"
    ///   (`owners_may_play_until_next_end`).
    pub(super) fn permit_special_cast(
        &mut self,
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    ) -> Option<Vec<String>> {
        if let Some(said) = self.one_with_affinity(player, cards, duration, terms) {
            return Some(said);
        }
        if player == Players::OwnerOf(cards)
            && cards == Objects::Those
            && duration == Duration::EndOfTheirNextTurn
            && terms == CastTerms::PLAIN.played()
        {
            return Some(vec![
                "for each of those cards, its owner may play it until the end of their next turn"
                    .to_owned(),
            ]);
        }
        // "You may cast spells from among those cards this turn", of one card from each player.
        if player == Players::You
            && cards == Objects::Those
            && self.is_plural(cards)
            && duration == Duration::EndOfTurn
            && terms == CastTerms::PLAIN.pay_life_mana_value().worded_this_turn()
        {
            self.may = true;
            let cast = self.clause(player, ("cast", "casts"), |_| {
                "spells from among those cards this turn".to_owned()
            });
            let pay = "if you cast a spell this way, pay life equal to that spell's mana value \
                       rather than pay its mana cost";
            return Some(vec![cast, pay.to_owned()]);
        }
        if cards == Objects::Milled
            && duration == Duration::EndOfTurn
            && terms == CastTerms::PLAIN.played().worded_this_turn()
        {
            self.may = true;
            return Some(vec![self.clause(player, ("play", "plays"), |_| {
                "that card this turn".to_owned()
            })]);
        }
        if player == Players::You
            && cards == Objects::Those
            && duration == Duration::EndOfTurn
            && terms
                == CastTerms::PLAIN
                    .any_mana()
                    .exiled_instead()
                    .worded_this_turn()
        {
            return Some(vec![
                "you may cast it this turn, and mana of any type can be spent to cast that spell"
                    .to_owned(),
                "if that spell would be put into a graveyard, exile it instead".to_owned(),
            ]);
        }
        None
    }

    /// "Copy them. You may cast any number of the copies": copies of several cards, offered one
    /// after another.
    pub(super) fn cast_copies(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
    ) -> Vec<String> {
        let them = self.objects(cards);
        self.may = true;
        if let (true, Some(each)) = (terms == CastTerms::PLAIN, Self::each_marked_card(cards)) {
            let cast = self.clause(player, ("cast", "casts"), |_| "the copies".to_owned());
            return vec![format!("copy {each}"), cast];
        }
        let free = if terms.free {
            " without paying their mana costs"
        } else {
            ""
        };
        let cast = self.clause(player, ("cast", "casts"), |_| {
            format!("any number of the copies{free}")
        });
        vec![format!("copy {them}"), cast]
    }

    /// "Each exiled card you own with a kick counter on it", of the cards in exile that `cards` finds
    /// by their owner and one kind of counter alone.
    fn each_marked_card(cards: Objects) -> Option<String> {
        let Objects::All {
            zone: Zone::Exile,
            filter:
                Filter::All(
                    &[
                        Filter::Owned(&Players::You),
                        Filter::WithCounter(Some(kind)),
                    ],
                ),
        } = cards
        else {
            return None;
        };
        let counter = super::words::with_article(&format!("{} counter", kind.name()));
        Some(format!("each exiled card you own with {counter} on it"))
    }

    /// "Once during each of your turns, you may play a land or cast a permanent spell from among cards in
    /// your graveyard that were put there from your library this turn"
    /// ([`Ability::play_one_from_graveyard_each_turn_among`]).
    pub(super) fn play_one_among_graveyard(&mut self, among: &crate::EachTurnAmong) -> String {
        let spell = self.noun(among.spells, Kind::Spell).indefinite(Kind::Spell);
        let kind = Kind::Card(Some(Zone::Graveyard));
        let cards = self.noun(among.cards, kind).plural(kind);
        // The graveyard is yours, so the library is too.
        let there = super::zone_moves::put_there(among.cards, true)
            .map_or_else(String::new, |there| {
                format!(" {}", there.replace("their library", "your library"))
            });
        format!(
            "once during each of your turns, you may play a land or cast {spell} from among {cards} in \
             your graveyard{there}"
        )
    }

    /// "You may cast an artifact spell from among them this turn. If you do, it has affinity for
    /// artifacts" ([`CastTerms::with_affinity`]).
    fn one_with_affinity(
        &mut self,
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    ) -> Option<Vec<String>> {
        let &quality = Ability::affinity_quality(terms.given_affinity()?)?;
        let said = CastTerms {
            spell: None,
            affinity: None,
            ..terms
        };
        if (player, cards) != (Players::You, Objects::Those)
            || duration != Duration::EndOfTurn
            || said != CastTerms::PLAIN.once()
        {
            return None;
        }
        let spell = self
            .noun(*terms.spell?, Kind::Spell)
            .indefinite(Kind::Spell);
        let quality = self.noun(quality, Kind::Permanent).plural(Kind::Permanent);
        Some(vec![
            format!("you may cast {spell} from among them this turn"),
            format!("if you do, it has affinity for {quality}"),
        ])
    }

    /// "During any turn you attacked with a commander, you may play that card", of a permission that
    /// asks for something done that turn. It lasts as long as the card stays exiled, which the text
    /// leaves to be read.
    pub(super) fn permit_during_turn(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
    ) -> Option<Vec<String>> {
        let Some(
            &condition @ (Condition::PutCounterThisTurn(..)
            | Condition::AttackedWith(..)
            | Condition::AttackedWithThis(_)
            | Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesAttacked, Span::ThisTurn),
                ..,
            )),
        ) = terms.only_if
        else {
            return None;
        };
        // "You attacked with three or more creatures", where the tally's own words name the creatures
        // first.
        let condition = if let Condition::Compare(_, comparison, least) = condition {
            let declared = Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn);
            Condition::Compare(declared, comparison, least)
        } else {
            condition
        };
        let condition = self.condition(condition);
        let turn = condition.strip_suffix(" this turn").unwrap_or(&condition);
        let plain = CastTerms {
            only_if: None,
            worded_this_turn: true,
            ..terms
        };
        let mut clauses = self.permit_cast(player, cards, Duration::EndOfTurn, plain);
        clauses[0] = format!(
            "during any turn {turn}, {}",
            clauses[0].replacen(" this turn", "", 1)
        );
        Some(clauses)
    }
}

impl Ctx {
    /// "If that spell would be put into your graveyard, exile it instead", or of one kind of
    /// spell alone ([`CastTerms::exiled_if`]).
    pub(super) fn exiled_clause(&mut self, card: Objects, terms: CastTerms) -> String {
        let graveyard = if self.is_in_your_graveyard(card) {
            "your"
        } else {
            "a"
        };
        let spell = match terms.exiled_if {
            Some(&kind) => {
                let spell = self.noun(kind, Kind::Spell).indefinite(Kind::Spell);
                format!("{spell} cast this way")
            }
            None => "that spell".to_owned(),
        };
        format!("if {spell} would be put into {graveyard} graveyard, exile it instead")
    }

    /// Whether `card` is a target in your graveyard, so that the spell it becomes would be put
    /// into yours too, rather than one in any graveyard.
    fn is_in_your_graveyard(&self, card: Objects) -> bool {
        const YOURS: Filter = Filter::Whose(&Players::You);
        // "A spell from your graveyard", none of which is a target.
        if let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::You,
            ..
        } = card
        {
            return true;
        }
        let Objects::Target(spec) = card else {
            return false;
        };
        (self.targets.get(spec.index())).is_some_and(|target| {
            if let Filter::All(parts) = target.filter {
                parts.contains(&YOURS)
            } else {
                target.filter == YOURS
            }
        })
    }
}

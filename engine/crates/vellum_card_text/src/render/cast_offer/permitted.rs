//! What a permission to cast or play cards says of them beyond the offer: which of several cards it
//! is for, what it costs and what mana pays for it.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::with_article;
use crate::continuous::{Governed, RuleChange};
use crate::effect::{CastTerms, Objects, Players, Recipients};
use crate::filter::Filter;

impl Ctx {
    /// "You may cast instant and sorcery spells from among them this turn without paying their mana
    /// costs", "you may cast spells with exactly three colors from among them this turn", "you may
    /// cast red spells from among them this turn": of the
    /// cards just moved, those of one kind of spell ([`CastTerms::spell`]).
    pub(in crate::render) fn spells_from_among_them(
        &mut self,
        cards: Objects,
        duration: crate::Duration,
        terms: CastTerms,
    ) -> Option<String> {
        let said = CastTerms {
            spell: None,
            ..terms
        };
        if cards != Objects::Those || duration != crate::Duration::EndOfTurn {
            return None;
        }
        let spells = if terms.of_instants_and_sorceries()
            && said == CastTerms::PLAIN.free().worded_this_turn()
        {
            "instant and sorcery spells from among them this turn without paying their mana costs"
                .to_owned()
        } else if terms.of_three_colors() && said == CastTerms::PLAIN.worded_this_turn() {
            "spells with exactly three colors from among them this turn".to_owned()
        } else if terms.of_one_color().is_some()
            && said == CastTerms::PLAIN.worded_this_turn()
            && let Some(&kind) = terms.spell
        {
            let spells = self.noun(kind, Kind::Spell).plural(Kind::Spell);
            format!("{spells} from among them this turn")
        } else {
            return None;
        };
        self.may = true;
        Some(spells)
    }

    /// "An instant or sorcery spell from among those exiled cards": one spell from among the cards
    /// just exiled ([`CastTerms::once`]), or "a creature spell from among cards exiled with this
    /// artifact without paying its mana cost".
    pub(in crate::render) fn one_from_among_them(
        &mut self,
        cards: Objects,
        terms: CastTerms,
    ) -> Option<String> {
        let said = CastTerms {
            spell: None,
            ..terms
        };
        // "Noncreature spells from among those cards": as many as the player likes.
        if cards == Objects::Those && terms.of_noncreatures() && said == CastTerms::FREE {
            return Some(
                "noncreature spells from among those cards without paying their mana costs".into(),
            );
        }
        let (from, after) = if cards == Objects::Those && said == CastTerms::PLAIN.once() {
            ("those exiled cards", "")
        } else if cards == Objects::ExiledWithThis && said == CastTerms::FREE.once() {
            ("cards exiled with ~", " without paying its mana cost")
        } else {
            return None;
        };
        let from = from.replace('~', &self.this);
        let kind = super::super::filters::Kind::Spell;
        let spell = match terms.spell {
            Some(&spells) => self.noun(spells, kind).indefinite(kind),
            None => "a spell".to_owned(),
        };
        Some(format!("{spell} from among {from}{after}"))
    }

    /// "Until end of turn, you may play one of those cards", "you may play up to two of those cards
    /// until the end of your next turn": what goes before the clause, the cards, and what goes after
    /// it, for a permission to play a number of cards ([`CastTerms::max_casts`]).
    pub(in crate::render) fn so_many_of_them(
        &self,
        cards: Objects,
        what: &str,
        duration: crate::Duration,
        terms: CastTerms,
    ) -> Option<(String, String, String)> {
        let most = terms.max_casts.filter(|_| terms.played)?;
        let all = match cards {
            Objects::Those => "those cards",
            Objects::ExiledThisWay | Objects::ExiledForThisCost => "the exiled cards",
            _ => what,
        };
        let before = self.duration_prefix(duration);
        if most == 1 {
            return Some((before, format!("one of {all}"), String::new()));
        }
        let cards = format!("up to {} of {all}", super::super::words::number(most));
        // The time goes after the cards: " until the end of your next turn".
        let after = format!(" {}", before.trim_end_matches(", "));
        Some((String::new(), cards, after))
    }

    /// Adds to the last of `clauses`, the clause that permits the cast, that other mana may be spent as
    /// mana of any color: "and you may spend mana as though it were mana of any color to cast it".
    pub(in crate::render) fn spend_as_any_color(
        &mut self,
        player: Players,
        terms: CastTerms,
        several: bool,
        clauses: &mut [String],
    ) {
        let mana = if terms.any_color {
            "mana"
        } else if terms.colorless_any_color {
            "colorless mana"
        } else {
            return;
        };
        let spells = if several {
            "those spells"
        } else if terms.max_casts.is_some() {
            "it"
        } else {
            "that spell"
        };
        self.may = true;
        let spend = self.clause(player, ("spend", "spends"), |_| {
            format!("{mana} as though it were mana of any color to cast {spells}")
        });
        let last = clauses
            .last_mut()
            .expect("the clause that permits the cast");
        *last = format!("{last}, and {spend}");
    }

    /// "If you cast a spell this way, pay life equal to its mana value rather than paying its mana
    /// cost" ([`CastTerms::pay_life_mana_value`]).
    pub(in crate::render) fn life_for_mana_value(
        &mut self,
        player: Players,
        terms: CastTerms,
    ) -> Option<String> {
        if !terms.pay_life_mana_value {
            return None;
        }
        let pay = "pay life equal to its mana value rather than paying its mana cost";
        Some(if self.player(player) == "you" {
            format!("if you cast a spell this way, {pay}")
        } else {
            format!("if they cast a spell this way, they {pay}")
        })
    }

    /// "You may play that card this turn. You may cast Equipment spells this way without paying their
    /// mana costs."
    pub(in crate::render) fn permit_play_free_for(
        &mut self,
        player: Players,
        cards: Objects,
        duration: crate::Duration,
        terms: CastTerms,
        free_for: crate::Filter,
    ) -> Vec<String> {
        let mut clauses = self.permit_cast(player, cards, duration, terms);
        let spells = self
            .noun(free_for, super::super::filters::Kind::Spell)
            .plural(super::super::filters::Kind::Spell);
        self.may = true;
        clauses.push(self.clause(player, ("cast", "casts"), |_| {
            format!("{spells} this way without paying their mana costs")
        }));
        clauses
    }
}

impl Ctx {
    /// "A spell cast this way costs {2} more to cast", or "if that spell doesn't target a creature
    /// you control, it costs {8} more to cast this way", where the terms raise the cost.
    pub(in crate::render) fn costs_more(&mut self, terms: CastTerms) -> Option<String> {
        let more = terms.costs_more;
        if let Some(target) = terms.lowered_by().and_then(|rule| self.one_targeted(rule)) {
            return Some(format!(
                "if that spell doesn't target {target}, it costs {{{more}}} more to cast this way"
            ));
        }
        (more > 0).then(|| format!("a spell cast this way costs {{{more}}} more to cast"))
    }

    /// What a change to the cost of spells that target something says they target: "a creature you
    /// control".
    fn one_targeted(&mut self, rule: &RuleChange) -> Option<String> {
        if let Governed::SpellCosts {
            spells:
                Filter::Targets {
                    what: Recipients::Permanents(Objects::All { filter, .. }),
                    ..
                },
            ..
        } = rule.what
        {
            let noun = self
                .noun(*filter, Kind::Permanent)
                .singular(Kind::Permanent);
            Some(with_article(&noun))
        } else {
            None
        }
    }
}

//! A permission to cast or play cards for a while, and an offer to cast one as an effect resolves:
//! "until end of turn, you may play that card", "you may cast target card this turn".

use super::super::Ctx;
use super::super::words::{duration_suffix, is_it};
use crate::continuous::Duration;
use crate::effect::{Amount, CastFace, CastTerms, Objects, Players};

impl Ctx {
    /// How long a permission for `cards`, said as `what`, lasts: what goes before the clause,
    /// how the clause names the cards, and what goes after it.
    #[allow(clippy::too_many_lines, reason = "one arm for each duration's words")]
    fn permitted_when(
        &self,
        cards: Objects,
        what: String,
        duration: Duration,
        terms: CastTerms,
    ) -> (String, String, String) {
        match duration {
            Duration::Indefinite => super::super::plays::permitted_while_exiled(cards, what),
            Duration::EndOfTurn
                if cards == Objects::Those && is_it(&what) && !terms.worded_this_turn =>
            {
                (
                    "until end of turn, ".to_owned(),
                    "that card".to_owned(),
                    String::new(),
                )
            }
            Duration::EndOfTurn if is_it(&what) && cards == Objects::Those => (
                String::new(),
                "that card".to_owned(),
                " this turn".to_owned(),
            ),
            // "Until end of turn, you may play those cards."
            Duration::EndOfTurn
                if cards == Objects::Those
                    && what == "them"
                    && terms.played
                    && !terms.worded_this_turn =>
            {
                (
                    "until end of turn, ".to_owned(),
                    "those cards".to_owned(),
                    String::new(),
                )
            }
            // "Exile the top X cards of your library ... You may play those cards this turn."
            Duration::EndOfTurn if what == "them" && cards == Objects::Those => (
                String::new(),
                "those cards".to_owned(),
                " this turn".to_owned(),
            ),
            Duration::EndOfTurn => (String::new(), what, " this turn".to_owned()),
            Duration::UntilYourNextEndStep if is_it(&what) && cards == Objects::Those => (
                String::new(),
                "that card".to_owned(),
                " until your next end step".to_owned(),
            ),
            Duration::UntilYourNextEndStep if what == "them" && cards == Objects::Those => (
                String::new(),
                "those cards".to_owned(),
                " until your next end step".to_owned(),
            ),
            Duration::UntilYourNextTurn
            | Duration::UntilTurnedFaceDown
            | Duration::UntilYourNextEndStep
            | Duration::UntilYourNextUpkeep
            | Duration::UntilNextEndStep
            | Duration::UntilEndOfYourNextUpkeep
            | Duration::EndOfNextTurn
            | Duration::UntilTheirNextUntapStep(_)
            | Duration::UntilTheirNextTurn(_)
            | Duration::DuringTheirNextTurn
            | Duration::EndOfTurnOrRolled(_)
            | Duration::WhileFirstCarriedRemains
            | Duration::UntilPlayerCasts(_) => {
                let suffix = duration_suffix(duration, &self.this);
                (String::new(), what, suffix)
            }
            // "They may play those cards until the end of their next turn."
            Duration::EndOfTheirNextTurn => {
                let cards = match what.as_str() {
                    "it" => "that card".to_owned(),
                    "them" => "those cards".to_owned(),
                    _ => what,
                };
                let suffix = duration_suffix(duration, &self.this);
                (String::new(), cards, suffix)
            }
            // "Until that player's next end step, they may play that card", ahead of the clause.
            Duration::UntilTheirNextEndStep
            | Duration::WhileTopOfLibrary
            | Duration::ThroughNextCombat(_) => {
                let cards = match what.as_str() {
                    "it" => "that card".to_owned(),
                    "them" => "those cards".to_owned(),
                    _ => what,
                };
                (self.duration_prefix(duration), cards, String::new())
            }
            // "Until the end of your next turn, you may play that card", ahead of the clause.
            Duration::EndOfYourNextTurn if is_it(&what) && cards == Objects::Those => (
                "until the end of your next turn, ".to_owned(),
                "that card".to_owned(),
                String::new(),
            ),
            Duration::EndOfYourNextTurn if what == "them" && cards == Objects::Those => (
                "until the end of your next turn, ".to_owned(),
                "those cards".to_owned(),
                String::new(),
            ),
            // "You may play that card until you exile another card with this creature."
            Duration::UntilAnotherExiledWithThis => {
                let card = match what.as_str() {
                    "it" => "that card".to_owned(),
                    "them" => "those cards".to_owned(),
                    _ => what,
                };
                let until = format!(" until you exile another card with {}", self.this);
                (String::new(), card, until)
            }
            Duration::WhileSameController => (
                String::new(),
                what,
                " for as long as they control it".to_owned(),
            ),
            Duration::WhileControlled => (
                String::new(),
                what,
                " until you lose control of the spell or the permanent it becomes".to_owned(),
            ),
            Duration::WhileAttached => (
                String::new(),
                what,
                " until it becomes unattached".to_owned(),
            ),
            // "For as long as you control Hama, you may cast the exiled card." Oracle says of a
            // card that may be played "you may play that card for as long as ...".
            Duration::WhileSource(_)
                if is_it(&what) && cards == Objects::Those && !terms.played =>
            {
                (
                    self.duration_prefix(duration),
                    "the exiled card".to_owned(),
                    String::new(),
                )
            }
            Duration::EndOfYourNextTurn
            | Duration::EndOfCombat
            | Duration::UntilThisCardCastFromExile
            | Duration::ControllersNextCombat
            | Duration::ThatCombat
            | Duration::WhileSource(_)
            | Duration::WhileMonarch(_)
            | Duration::WhileAffectedHas(_)
            | Duration::WhileAffectedTapped
            | Duration::WhileAnyCarriedExiled
            | Duration::WhilePlayerHas(_)
            | Duration::WhileSourceTappedAnd(_)
            | Duration::WhileAffectedMatches(_)
            | Duration::WhileAttachedToIt(_)
            | Duration::WhileTapped(_) => (self.duration_prefix(duration), what, String::new()),
        }
    }

    /// "Until end of turn, you may cast that card", "you may cast target card this turn", or
    /// "for as long as that card remains exiled, you may play it", with any extra casting terms,
    /// such as "until end of turn, you may play that card without paying its mana cost".
    pub(in crate::render) fn permit_cast(
        &mut self,
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    ) -> Vec<String> {
        if let Some(clauses) = self.permit_during_turn(player, cards, terms) {
            return clauses;
        }
        if let Some(gained) = Self::graveyard_cards_gain_cast(player, cards, duration, terms) {
            return vec![gained];
        }
        if let Some(lands) = self.lands_from_among_them(player, cards, duration, terms) {
            return vec![lands];
        }
        if let Some(spells) = self.spells_from_among_them(cards, duration, terms) {
            return vec![self.clause(player, ("cast", "casts"), |_| spells)];
        }
        if let Some(one) = self.one_from_among_them(cards, terms) {
            self.may = true;
            let cast = self.clause(player, ("cast", "casts"), |_| one);
            return vec![format!("{}{cast}", self.duration_prefix(duration))];
        }
        if terms.adventure_only {
            return vec![self.cast_as_an_adventure(player, cards, duration)];
        }
        let what = self.taken_from(cards);
        // "It becomes plotted." (see CR 702.170c): the card's owner may cast it as a plotted
        // card, which the reminder text says.
        if terms == CastTerms::PLOTTED && duration == Duration::Indefinite {
            return vec![format!("{what} becomes plotted")];
        }
        // "It becomes foretold." (see CR 702.143d): the card's owner may cast it as a foretold card.
        if terms == CastTerms::FORETOLD && duration == Duration::Indefinite {
            return vec![format!("{what} becomes foretold")];
        }
        if terms == CastTerms::FORETOLD_FOR_LESS && duration == Duration::Indefinite {
            return vec![
                format!("{what} becomes foretold"),
                "its foretell cost is its mana cost reduced by {2}".to_owned(),
            ];
        }
        let (before, it, after) = self
            .so_many_of_them(cards, &what, duration, terms)
            .unwrap_or_else(|| self.permitted_when(cards, what, duration, terms));
        let it = if terms.of_permanents() {
            "permanent spells from among them".to_owned()
        } else {
            it
        };
        self.may = true;
        let several = terms.max_casts != Some(1)
            && (it == "them" || it.ends_with("cards") || terms.of_permanents());
        let verb = if terms.played {
            ("play", "plays")
        } else {
            ("cast", "casts")
        };
        let timing = if terms.later_turns {
            " on a later turn"
        } else if terms.during_your_turn {
            " during your turn"
        } else {
            ""
        };
        let free = super::super::instead_of_cost::instead_of_mana_cost(terms, several);
        let only_if = terms
            .only_if
            .map_or_default(|condition| format!(" if {}", self.condition(*condition)));
        let cast = if duration == Duration::UntilTheirNextEndStep
            && matches!(player, Players::Target(_) | Players::ThatPlayer)
        {
            self.may = false;
            format!("they may {} {it}{after}{timing}{free}{only_if}", verb.0)
        } else {
            self.clause(player, verb, |_| {
                format!("{it}{after}{timing}{free}{only_if}")
            })
        };
        let mut clauses = vec![format!("{before}{cast}")];
        clauses.extend(self.costs_more(terms));
        if terms.gives_undaunted() {
            clauses.push("that spell has undaunted".to_owned());
        }
        clauses.extend(super::super::cast_extras::entering_tapped(terms, several));
        if terms.any_mana {
            super::super::top_cards::spend_any_mana(&mut clauses, several);
        }
        self.spend_as_any_color(player, terms, several, &mut clauses);
        clauses.extend(self.life_for_mana_value(player, terms));
        if terms.exiled_instead {
            let graveyard = self.possessive(player);
            clauses.push(format!(
                "if that spell would be put into {graveyard} graveyard, exile it instead"
            ));
        }
        if terms.bottomed_instead {
            clauses.push(super::super::cast_offer::BOTTOMED_INSTEAD.to_owned());
        }
        clauses.extend(super::super::cast_extras::limited(terms));
        clauses
    }

    /// "You may cast that card without paying its mana cost", or with `copy`, "copy that
    /// card. You may cast the copy without paying its mana cost" (see CR 707.12).
    #[allow(clippy::too_many_arguments)]
    pub(in crate::render) fn may_cast(
        &mut self,
        player: Players,
        card: Objects,
        terms: CastTerms,
        free_below: Option<Amount>,
        copy: bool,
        face: CastFace,
        within_x: bool,
        any_number: bool,
    ) -> Vec<String> {
        if any_number && !(copy && self.costs_exiled_card()) {
            if copy {
                return self.cast_copies(player, card, terms);
            }
            if face == CastFace::Played {
                return vec![self.play_any_number(player, card, terms)];
            }
            return vec![self.cast_any_number(player, card, terms, free_below)];
        }
        if terms.mana_only_from_lands {
            return self.plays_with_lands_mana(player, card, terms);
        }
        if within_x || face != CastFace::Up {
            return self.cast_face_down(player, card, terms.free, face, within_x);
        }
        if copy
            && let Some(said) =
                super::super::cast_extras::cheaper_copy(player, card, terms, free_below)
        {
            return said;
        }
        let mut clauses = self.cast_offer(player, card, terms, free_below);
        if copy {
            let named = self.objects(card);
            for clause in &mut clauses {
                *clause = clause.replacen(&format!(" {named}"), " the copy", 1);
            }
            // A new sentence names a card an instruction before moved as "that card".
            let copied = if is_it(&named) { "that card" } else { &named };
            // An ability of the card itself, which it gained: "Create a copy of this card."
            let made = if card == Objects::This {
                format!("create a copy of {copied}")
            } else {
                format!("copy {copied}")
            };
            clauses.insert(0, made);
        }
        clauses
    }
}

//! The offer to cast a card as an ability resolves ([`crate::Effect::MayCast`]): "you may cast
//! that card without paying its mana cost", "you may cast a noncreature spell from your hand".

use super::filters::{Kind, zone_name};
use super::words::with_article;
use super::{Ctx, EachObject};
use crate::CastBudget;
use crate::continuous::{Governed, RuleChange};
use crate::effect::{
    Amount, CastSubstitute, CastTerms, Condition, Effect, LibraryPosition, Objects, Players, PutTo,
    Recipients, Taken,
};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::target::TargetKind;

/// How text names the one card an exile-until instruction stopped at.
pub(super) const FOUND_CARD: &str = "that card";

/// What a spell cast on [`CastTerms::bottomed_instead`] does as it leaves the stack.
pub(super) const BOTTOMED_INSTEAD: &str = "if that spell would be put into a graveyard, put it on \
                                           the bottom of its owner's library instead";

impl Ctx {
    /// "You may cast [card]" on `terms`, without paying its mana cost where they say so, and only
    /// within the mana value `free_below` sets.
    pub(super) fn cast_offer(
        &mut self,
        player: Players,
        card: Objects,
        terms: CastTerms,
        free_below: Option<Amount>,
    ) -> Vec<String> {
        self.may = !terms.mandatory;
        let mut clauses = vec![self.clause(player, ("cast", "casts"), |c| {
            // "You may cast a spell from your hand without paying its mana cost if it has the same
            // name as a spell that was cast this turn", as Twinning Glass says.
            let same_name = terms.spell == Some(&Filter::SameNameAsSpellCastThisTurn);
            let kind = terms.spell.copied().filter(|_| !same_name);
            let mut cast = c.spell_offered(card, kind);
            if terms.free {
                cast.push_str(" without paying its mana cost");
            }
            if same_name {
                cast.push_str(" if it has the same name as a spell that was cast this turn");
            }
            if let Some(mana) = terms.instead {
                let paid = super::words::mana_text(mana);
                cast = format!("{cast} by paying {paid} rather than paying its mana cost");
            }
            if let Some(kind) = terms.counters_for_mana_value {
                let symbol = super::counter_payment(kind, 1);
                cast = format!(
                    "{cast} by paying an amount of {symbol} equal to its mana value rather than \
                     paying its mana cost"
                );
            }
            if terms.any_mana {
                cast.push_str(", and mana of any type can be spent to cast that spell");
            }
            if terms.mandatory {
                cast.push_str(" if able");
            }
            match free_below {
                // Beseech the Mirror names the largest value allowed: "mana value is 4 or less".
                Some(Amount::Fixed(below)) if below > 0 => {
                    format!("{cast} if that spell's mana value is {} or less", below - 1)
                }
                // "You may cast a permanent spell with equal or lesser mana value from your
                // hand": no more than the spell the trigger saw.
                Some(Amount::Plus(1, &Amount::ManaValue(Objects::TriggeredOn)))
                    if cast.contains(" spell from ") =>
                {
                    let said = " spell with equal or lesser mana value from ";
                    cast.replacen(" spell from ", said, 1)
                }
                // "A spell with lesser mana value that shares a card type with it from your hand".
                Some(Amount::ManaValue(Objects::TriggeredOn))
                    if matches!(card, Objects::InZoneOf { .. }) && cast.contains(" spell ") =>
                {
                    cast.replacen(" spell ", " spell with lesser mana value ", 1)
                }
                Some(below) => {
                    let limit = c.amount(below);
                    format!("{cast} if the spell's mana value is less than {limit}")
                }
                None => cast,
            }
        })];
        let less = terms.costs_less;
        if less > 0 {
            clauses.push(format!("it costs {{{less}}} less to cast this way"));
        }
        if terms.exiled_instead {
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
            clauses.push(format!(
                "if {spell} would be put into {graveyard} graveyard, exile it instead"
            ));
        }
        if terms.bottomed_instead {
            clauses.push(BOTTOMED_INSTEAD.to_owned());
        }
        clauses
    }

    /// "You may cast any number of spells with mana value X or less from among them without
    /// paying their mana costs."
    pub(super) fn cast_any_number(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
        below: Option<Amount>,
    ) -> String {
        self.may = true;
        self.clause(player, ("cast", "casts"), |c| {
            let limit = match below {
                // "Less than or equal to the number of Officers you control".
                Some(Amount::Plus(1, &most @ Amount::Count(_))) => {
                    let most = c.amount(most);
                    format!(" with mana value less than or equal to {most}")
                }
                Some(Amount::Plus(1, &most)) => {
                    let most = if matches!(most, Amount::Fixed(_)) {
                        c.amount(most)
                    } else {
                        "X".to_owned()
                    };
                    format!(" with mana value {most} or less")
                }
                Some(below) => format!(" with mana value less than {}", c.amount(below)),
                None => String::new(),
            };
            // "Any number of instant and/or sorcery spells from among the exiled cards".
            let exiled = c.ability.is_some_and(|ability| {
                matches!(ability.body(), crate::ability::Behavior::Data(
                    crate::Effect::Sequence(steps)
                ) if steps.iter().any(|step| matches!(
                    step,
                    crate::Effect::Exile(Objects::LibraryTop { .. })
                )))
            });
            let exiled_spells = match (cards, terms.spell) {
                (Objects::Those, Some(&Filter::Types(types))) if exiled => {
                    Some(super::words::types(types))
                }
                _ => None,
            };
            let (spells, cards) = match exiled_spells {
                Some(kinds) => (
                    format!("{} spells", super::words::list(&kinds, "and/or")),
                    "the exiled cards".to_owned(),
                ),
                None => ("spells".to_owned(), c.objects(cards)),
            };
            let free = if terms.free {
                " without paying their mana costs"
            } else {
                ""
            };
            format!("any number of {spells}{limit} from among {cards}{free}")
        })
    }

    /// "You may play lands and cast spells from among cards exiled this way without paying their
    /// mana costs."
    pub(super) fn play_any_number(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
    ) -> String {
        self.may = true;
        self.clause(player, ("play", "plays"), |c| {
            let cards = c.objects(cards);
            let free = if terms.free {
                " without paying their mana costs"
            } else {
                ""
            };
            format!("lands and cast spells from among {cards}{free}")
        })
    }

    /// "You may cast up to two spells from among them without paying their mana costs".
    pub(super) fn cast_up_to(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
        most: CastBudget,
    ) -> Vec<String> {
        // "Copy those cards. Cast the copies if able without paying their mana costs."
        if most.if_able && most.copy {
            let copy = if cards == Objects::Those {
                "copy those cards".to_owned()
            } else {
                format!("copy {}", self.objects(cards))
            };
            let cast = self.clause(player, ("cast", "casts"), |_| {
                "the copies if able without paying their mana costs".to_owned()
            });
            return vec![copy, cast];
        }
        // "The player casts it without paying its mana cost if able."
        if most.if_able {
            let cast = self.clause(player, ("cast", "casts"), |c| {
                let what = if cards == Objects::Those && most.spells == 1 {
                    "it".to_owned()
                } else {
                    c.objects(cards)
                };
                let free = if terms.free {
                    " without paying its mana cost"
                } else {
                    ""
                };
                format!("{what}{free} if able")
            });
            return vec![cast];
        }
        if let Some(clauses) = self
            .cast_two_targets(player, cards, terms, most)
            .or_else(|| self.cast_one_of_each_graveyard(player, cards, terms))
        {
            return clauses;
        }
        if let Some(clauses) = self.copies_within_total(player, cards, terms, most) {
            return clauses;
        }
        self.may = true;
        let cast = self.clause(player, ("cast", "casts"), |c| {
            let free = if terms.free {
                " without paying their mana costs"
            } else {
                ""
            };
            let number = super::words::number(most.spells);
            let Some(total) = most.total_mana_value else {
                let cards = c.objects(cards);
                return format!("up to {number} spells from among {cards}{free}");
            };
            // "Up to two instant and/or sorcery spells with total mana value 6 or less from
            // your graveyard and/or hand".
            let spells = terms.spell.map_or_else(
                || "spells".to_owned(),
                |kind| {
                    let noun = c.noun(*kind, Kind::Spell).plural(Kind::Spell);
                    noun.replace(" or ", " and/or ")
                },
            );
            let from = if let Objects::CardsIn { players, zones } = cards {
                let zones: Vec<&str> = zones.iter().map(|&zone| zone_name(zone)).collect();
                format!("{} {}", c.zone_owner(*players), zones.join(" and/or "))
            } else {
                c.objects(cards)
            };
            format!(
                "up to {number} {spells} with total mana value {total} or less from {from}{free}"
            )
        });
        let mut clauses = vec![cast];
        if terms.exiled_instead {
            let graveyard = self.possessive(player);
            clauses.push(format!(
                "if those spells would be put into {graveyard} graveyard, exile them instead"
            ));
        }
        clauses
    }

    /// "You may cast up to one target instant card and/or up to one target sorcery card from your
    /// graveyard each with mana value X or less without paying their mana costs. If a spell cast
    /// this way would be put into your graveyard, exile it instead": a cast of each of two optional
    /// targets that say the same of their cards but for the card type.
    fn cast_two_targets(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
        most: CastBudget,
    ) -> Option<Vec<String>> {
        let Objects::And(&first @ Objects::Target(_), &second @ Objects::Target(_)) = cards else {
            return None;
        };
        if most.spells != 2 || most.total_mana_value.is_some() || !terms.free {
            return None;
        }
        let (first, second) = (self.objects(first), self.objects(second));
        let (first, quality) = first.split_once(" card")?;
        let (second, same) = second.split_once(" card")?;
        let quality = quality.strip_suffix(" in your graveyard")?;
        if same.strip_suffix(" in your graveyard") != Some(quality) {
            return None;
        }
        let each = if quality.is_empty() { "" } else { " each" };
        self.may = true;
        let cast = self.clause(player, ("cast", "casts"), |_| {
            format!(
                "{first} card and/or {second} card from your graveyard{each}{quality} without \
                 paying their mana costs"
            )
        });
        let mut clauses = vec![cast];
        if terms.exiled_instead {
            clauses.push(
                "if a spell cast this way would be put into your graveyard, exile it instead"
                    .to_owned(),
            );
        }
        Some(clauses)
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

    /// "You may cast [card] by discarding a card rather than paying its mana cost."
    pub(super) fn cast_by(
        &mut self,
        player: Players,
        card: Objects,
        instead: CastSubstitute,
    ) -> Vec<String> {
        self.may = true;
        let paying = match instead {
            CastSubstitute::DiscardACard => "by discarding a card",
        };
        vec![self.clause(player, ("cast", "casts"), |c| {
            let cast = c.spell_offered(card, None);
            format!("{cast} {paying} rather than paying its mana cost")
        })]
    }

    /// A single spell may come from any of several zones. Keep the restrictions on the spell
    /// separate from those on the cards, such as who owns a card in exile.
    fn spell_sources(&mut self, cards: Objects, sources: &mut Vec<String>) -> bool {
        match cards {
            Objects::And(first, second) => {
                self.spell_sources(*first, sources) && self.spell_sources(*second, sources)
            }
            Objects::InZoneOf {
                zone,
                players,
                filter: Filter::Any,
            } => {
                let owner = self.possessive(*players);
                sources.push(format!("from {owner} {}", zone_name(zone)));
                true
            }
            Objects::All {
                zone: Zone::Exile,
                filter,
            } => {
                let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
                sources.push(format!("from among {cards} in exile"));
                true
            }
            _ => false,
        }
    }

    /// What is cast: one card by its name in the text, or of a group of cards one spell, "a
    /// noncreature spell from your hand", "an Ally spell from among cards you own exiled with
    /// this creature" (see CR 601.2a). `kind` is what the spell must be ([`CastTerms::spell`]).
    fn spell_offered(&mut self, card: Objects, kind: Option<Filter>) -> String {
        if matches!(card, Objects::And(..))
            && let Some(kind) = kind
        {
            let mut sources = Vec::new();
            if self.spell_sources(card, &mut sources) {
                let spell = self.spell_of(vec![kind]);
                return format!("{spell} {}", super::words::list(&sources, "or"));
            }
        }
        if card == Objects::ExceptThose(&Objects::ExiledWithThis) {
            return format!("a spell from among {}", self.objects(card));
        }
        if card == Objects::ExiledWithThis {
            if self.linked_this_way {
                return "a spell from among cards exiled this way".to_owned();
            }
            if let Some(kind) = kind {
                let spell = self.spell_of(vec![kind]);
                let this = self.objects(Objects::This);
                return format!("{spell} from among cards exiled with {this}");
            }
        }
        if let Objects::InZoneOf {
            zone,
            players,
            filter,
        } = card
        {
            let spell = match kind {
                Some(kind) if filter == Filter::Any => self.spell_of(vec![kind]),
                Some(kind) => self.spell_of(vec![kind, filter]),
                None => self.noun(filter, Kind::Spell).indefinite(Kind::Spell),
            };
            let owner = self.possessive(*players);
            return format!("{spell} from {owner} {}", zone_name(zone));
        }
        if let Objects::Matching(&Objects::ExiledWithThis, filter) = card {
            let (mut filters, yours) = without_owned(filter);
            filters.extend(kind);
            let spell = self.spell_of(filters);
            let own = if yours { " you own" } else { "" };
            let this = self.objects(Objects::This);
            return format!("{spell} from among cards{own} exiled with {this}");
        }
        // "A creature spell from among cards you own in exile with hatching counters on them".
        if let Objects::All {
            zone: Zone::Exile,
            filter,
        } = card
            && let Some(kind) = kind
        {
            let spell = self.spell_of(vec![kind]);
            let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
            return format!("{spell} from among {cards} in exile");
        }
        let named = self.objects(card);
        if self.targets_a_graveyard_card(card) {
            return from_graveyard(named);
        }
        named
    }

    fn targets_a_graveyard_card(&self, card: Objects) -> bool {
        let Objects::Target(spec) = card else {
            return false;
        };
        (self.targets.get(spec.index()))
            .is_some_and(|target| target.kind == TargetKind::GraveyardCard)
    }

    /// "An Ally spell": one spell that passes every one of `filters`.
    fn spell_of(&mut self, filters: Vec<Filter>) -> String {
        let mut noun = self.noun(Filter::Any, Kind::Spell);
        for filter in filters {
            self.add(&mut noun, filter, Kind::Spell);
        }
        noun.indefinite(Kind::Spell)
    }

    /// "If you didn't put a card into your hand this way, draw a card."
    fn took_none(&mut self, previous: Option<&Effect>, effect: &Effect) -> Option<Vec<String>> {
        let (
            Some(&Effect::Dig {
                take: Taken::Choose(choose),
                ..
            }),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                otherwise: None,
                ..
            },
        ) = (previous, effect)
        else {
            return None;
        };
        if !matches!(choose.to, PutTo::Hand { .. }) {
            return None;
        }
        let mut clauses = self.effect(effect);
        let first = clauses.first_mut()?;
        *first = first.replacen(
            "if you don't,",
            "if you didn't put a card into your hand this way,",
            1,
        );
        Some(clauses)
    }

    /// An instruction whose words depend on an optional cast, an owner's choice or an exile
    /// before it.
    pub(super) fn after_choice(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
    ) -> Option<Vec<String>> {
        let after = self.after_choosing(previous, effect);
        if let Some(clauses) = after.or_else(|| self.took_none(previous, effect)) {
            return Some(clauses);
        }
        // "If you don't cast that card this way, put it into your hand": the cast was offered
        // only within a mana value, so "if you don't" could be of an offer never made.
        if let (
            Some(Effect::MayCast {
                card,
                free_below: Some(_),
                ..
            }),
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then,
                otherwise: None,
            },
        ) = (previous, effect)
            // A cast from among a hand offers no one card to name, and Oracle says "if you
            // don't".
            && !matches!(card, Objects::InZoneOf { zone: Zone::Hand, .. })
        {
            return Some(self.unless_cast(*card, then));
        }
        // "Exile the top card of that player's library. Then you may sacrifice another creature or
        // artifact." What follows is about the exiled card, and the rest is done without one.
        if let (
            Some(Effect::Exile(_)),
            &Effect::If {
                condition: Condition::Did,
                then:
                    Effect::ForEachObject {
                        objects: Objects::Those,
                        effect: body,
                    },
                otherwise: Some(_),
            },
        ) = (previous, effect)
        {
            let saved = self.each.replace(EachObject {
                yours: false,
                reference: super::EXILED_CARD,
            });
            let mut clauses = self.effect(body);
            self.each = saved;
            super::clauses::prefix(&mut clauses, "then ");
            return Some(clauses);
        }
        // "The owner of target creature puts it into their library second from the top or on the
        // bottom. You create a Clue token."
        if let Some(Effect::PutIntoLibrary {
            position: LibraryPosition::FromTopOrBottom(_),
            ..
        }) = previous
        {
            self.state_you = true;
            return Some(self.effect(effect));
        }
        self.copies_of_exiled(previous, effect)
    }

    /// "You may cast instant and sorcery spells from among them this turn without paying their mana
    /// costs", "you may cast spells with exactly three colors from among them this turn", "you may
    /// cast red spells from among them this turn": of the
    /// cards just moved, those of one kind of spell ([`CastTerms::spell`]).
    pub(super) fn spells_from_among_them(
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
    pub(super) fn one_from_among_them(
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
        let kind = super::filters::Kind::Spell;
        let spell = match terms.spell {
            Some(&spells) => self.noun(spells, kind).indefinite(kind),
            None => "a spell".to_owned(),
        };
        Some(format!("{spell} from among {from}{after}"))
    }

    /// "Until end of turn, you may play one of those cards", "you may play up to two of those cards
    /// until the end of your next turn": what goes before the clause, the cards, and what goes after
    /// it, for a permission to play a number of cards ([`CastTerms::max_casts`]).
    pub(super) fn so_many_of_them(
        &self,
        cards: Objects,
        what: &str,
        duration: crate::Duration,
        terms: CastTerms,
    ) -> Option<(String, String, String)> {
        let most = terms.max_casts.filter(|_| terms.played)?;
        let all = match cards {
            Objects::Those => "those cards",
            Objects::ExiledThisWay => "the exiled cards",
            _ => what,
        };
        let before = self.duration_prefix(duration);
        if most == 1 {
            return Some((before, format!("one of {all}"), String::new()));
        }
        let cards = format!("up to {} of {all}", super::words::number(most));
        // The time goes after the cards: " until the end of your next turn".
        let after = format!(" {}", before.trim_end_matches(", "));
        Some((String::new(), cards, after))
    }

    /// Adds to the last of `clauses`, the clause that permits the cast, that other mana may be spent as
    /// mana of any color: "and you may spend mana as though it were mana of any color to cast it".
    pub(super) fn spend_as_any_color(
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
    pub(super) fn life_for_mana_value(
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
    pub(super) fn permit_play_free_for(
        &mut self,
        player: Players,
        cards: Objects,
        duration: crate::Duration,
        terms: CastTerms,
        free_for: crate::Filter,
    ) -> Vec<String> {
        let mut clauses = self.permit_cast(player, cards, duration, terms);
        let spells = self
            .noun(free_for, super::filters::Kind::Spell)
            .plural(super::filters::Kind::Spell);
        self.may = true;
        clauses.push(self.clause(player, ("cast", "casts"), |_| {
            format!("{spells} this way without paying their mana costs")
        }));
        clauses
    }

    /// "For each of those cards, its owner may play it for as long as it remains exiled."
    pub(super) fn owner_may_play(objects: Objects, effect: &Effect) -> Option<String> {
        let Effect::PermitCast {
            player: Players::OwnerOf(Objects::Each),
            cards: Objects::Each,
            duration: crate::Duration::Indefinite,
            terms,
        } = *effect
        else {
            return None;
        };
        let play = if terms == CastTerms::PLAIN.played() {
            "play"
        } else if terms == CastTerms::PLAIN {
            "cast"
        } else {
            return None;
        };
        (objects == Objects::Those)
            .then(|| format!("its owner may {play} it for as long as it remains exiled"))
    }

    /// "If you don't cast that card this way, put it into your hand."
    fn unless_cast(&mut self, card: Objects, then: &Effect) -> Vec<String> {
        let named = self.objects(card);
        // The condition has named the card, so the instruction says "it".
        let yours = self.each.as_ref().is_some_and(|each| each.yours);
        let saved = self.each.replace(EachObject {
            yours,
            reference: "it",
        });
        let mut clauses = self.effect(then);
        self.each = saved;
        super::clauses::prefix(
            &mut clauses,
            &format!("if you don't cast {named} this way, "),
        );
        clauses
    }
}

/// The parts of `filter` other than "you own", and whether it has that part.
fn without_owned(filter: Filter) -> (Vec<Filter>, bool) {
    const YOU_OWN: Filter = Filter::Owned(&Players::You);
    let parts = if let Filter::All(parts) = filter {
        parts.to_vec()
    } else {
        vec![filter]
    };
    let count = parts.len();
    let rest: Vec<Filter> = parts.into_iter().filter(|&part| part != YOU_OWN).collect();
    let yours = rest.len() < count;
    (rest, yours)
}

/// A cast of a targeted card says where it comes from: "target instant card from your
/// graveyard", and "from a graveyard" where it may be anyone's. A later mention ("that card")
/// stays as it is.
fn from_graveyard(named: String) -> String {
    if !named.contains("target ") {
        return named;
    }
    if !named.contains("graveyard") {
        return format!("{named} from a graveyard");
    }
    named
        .replacen(" in your graveyard", " from your graveyard", 1)
        .replacen(
            " in an opponent's graveyard",
            " from an opponent's graveyard",
            1,
        )
}

impl Ctx {
    /// "A spell cast this way costs {2} more to cast", or "if that spell doesn't target a creature
    /// you control, it costs {8} more to cast this way", where the terms raise the cost.
    pub(super) fn costs_more(&mut self, terms: CastTerms) -> Option<String> {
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

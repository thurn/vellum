//! The offer to cast a card as an ability resolves ([`crate::Effect::MayCast`]): "you may cast
//! that card without paying its mana cost", "you may cast a noncreature spell from your hand".

mod substitute;

use super::filters::{Kind, zone_name};
use super::{Ctx, EachObject};
use crate::CastBudget;
use crate::effect::{
    Amount, CastTerms, Condition, Effect, LibraryPosition, Objects, Players, PutTo, Taken,
};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::target::TargetKind;

mod permitted;

/// How text names the one card an exile-until instruction stopped at.
pub(super) const FOUND_CARD: &str = "that card";

/// What a spell cast on [`CastTerms::bottomed_instead`] does as it leaves the stack.
pub(super) const BOTTOMED_INSTEAD: &str = "if that spell would be put into a graveyard, put it on \
                                           the bottom of its owner's library instead";

impl Ctx {
    /// "You may cast [card]" on `terms`, without paying its mana cost where they say so, and only
    /// within the mana value `free_below` sets.
    #[allow(clippy::too_many_lines, reason = "one arm per wording of the limit")]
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
            if let Some(mana) = terms.surcharge_mana() {
                let more = super::words::mana_text(*mana);
                cast = format!("{cast} by paying {more} in addition to its other costs");
            }
            if terms.pay_life_mana_value {
                cast.push_str(
                    " by paying life equal to the spell's mana value rather than paying its mana cost",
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
                // "A spell with mana value X or less from your hand".
                Some(Amount::Plus(1, &Amount::X))
                    if cast.contains(" without paying its mana cost")
                        && cast.contains(" from ") =>
                {
                    cast.replacen(" from ", " with mana value X or less from ", 1)
                }
                // Tetsuo, Imperial Champion: "with mana value less than or equal to the greatest
                // mana value among Equipment attached to Tetsuo".
                Some(Amount::Plus(
                    1,
                    &most @ (Amount::Greatest(..)
                    | Amount::Count(..)
                    | Amount::X),
                ))
                    if cast.contains(" without paying its mana cost") =>
                {
                    let most = c.amount(most);
                    let said = format!(
                        " with mana value less than or equal to {most} without paying its mana cost"
                    );
                    cast.replacen(" without paying its mana cost", &said, 1)
                }
                // "You may cast a permanent spell with equal or lesser mana value from your
                // hand": no more than the spell the trigger saw.
                Some(Amount::Plus(1, &Amount::ManaValue(Objects::TriggeredOn)))
                    if cast.contains(" spell from ") =>
                {
                    let said = " spell with equal or lesser mana value from ";
                    cast.replacen(" spell from ", said, 1)
                }
                // "A spell with equal or lesser mana value from your hand": no more than the
                // targeted spell.
                Some(Amount::Plus(1, &Amount::ManaValue(Objects::Target(_))))
                    if matches!(
                        card,
                        Objects::InZoneOf {
                            zone: Zone::Hand,
                            ..
                        }
                    ) && cast.contains(" spell from ") =>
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
                // "An instant or sorcery spell with mana value less than or equal to the other
                // result from your hand", of two dice (`Ctx::assign_pair`).
                Some(Amount::Plus(1, &Amount::ThatMany))
                    if let Some(result) = c.result
                        && cast.contains(" spell from ") =>
                {
                    super::dice::spell_within(&cast, result)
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
            clauses.push(self.exiled_clause(card, terms));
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
            let (spells, from_where) = match exiled_spells {
                Some(kinds) => (
                    format!("{} spells", super::words::list(&kinds, "and/or")),
                    "from among the exiled cards".to_owned(),
                ),
                None => match cards {
                    Objects::InZoneOf {
                        zone: crate::Zone::Hand,
                        players,
                        filter: Filter::Any,
                    } => (
                        "spells".to_owned(),
                        format!("from {} hand", c.possessive(*players)),
                    ),
                    _ => (
                        "spells".to_owned(),
                        format!("from among {}", c.offered(cards)),
                    ),
                },
            };
            let free = if terms.free {
                " without paying their mana costs"
            } else {
                ""
            };
            format!("any number of {spells}{limit} {from_where}{free}")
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

    /// "Copy that card three times. You may cast the copies without paying their mana costs"
    /// ([`CastBudget::copies`]).
    fn copies_of_one(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
        count: u8,
    ) -> Vec<String> {
        self.may = true;
        let what = if cards == Objects::Those {
            "that card".to_owned()
        } else {
            self.objects(cards)
        };
        let cast = self.clause(player, ("cast", "casts"), |_| {
            let free = if terms.free {
                " without paying their mana costs"
            } else {
                ""
            };
            format!("the copies{free}")
        });
        let times = super::words::number(count);
        vec![format!("copy {what} {times} times"), cast]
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
        if most.again {
            return self.copies_of_one(player, cards, terms, most.spells);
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
            // "Up to two instant and/or sorcery spells with total mana value 6 or less from
            // your graveyard and/or hand".
            let spells = terms.spell.map_or_else(
                || "spells".to_owned(),
                |kind| {
                    let noun = c.noun(*kind, Kind::Spell).plural(Kind::Spell);
                    // The kinds are joined so, and "3 or less" after them is not.
                    match noun.split_once(" with ") {
                        Some((kinds, rest)) => {
                            format!("{} with {rest}", kinds.replace(" or ", " and/or "))
                        }
                        None => noun.replace(" or ", " and/or "),
                    }
                },
            );
            let Some(total) = most.total_mana_value else {
                let cards = c.objects(cards);
                return format!("up to {number} {spells} from among {cards}{free}");
            };
            let from = if let Objects::CardsIn { players, zones } = cards {
                let zones: Vec<&str> = zones.iter().map(|&zone| zone_name(zone)).collect();
                format!("{} {}", c.zone_owner(*players), zones.join(" and/or "))
            } else {
                c.objects(cards)
            };
            // "Any number of spells with total mana value 10 or less from among them".
            if most.spells == CastBudget::ANY_NUMBER {
                let among = if cards == Objects::Those {
                    "among them".to_owned()
                } else {
                    from
                };
                return format!(
                    "any number of {spells} with total mana value {total} or less from {among}{free}"
                );
            }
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
        // "An instant or sorcery spell from among them", of the cards just milled.
        if card == Objects::Milled
            && let Some(kind) = kind
        {
            let spell = self.spell_of(vec![kind]);
            return format!("{spell} from among them");
        }
        // "An instant or sorcery spell from among cards exiled this way".
        if card == Objects::ExiledThisWay
            && let Some(kind) = kind
        {
            let spell = self.spell_of(vec![kind]);
            return format!("{spell} from among cards exiled this way");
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
            // One spell out of anyone's graveyard: "from a graveyard".
            if zone == Zone::Graveyard && *players == Players::EachPlayer {
                return format!("{spell} from a graveyard");
            }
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
        // "A creature spell from among cards you own in exile with hatching counters on them",
        // "a spell from among cards you own in exile with dream counters on them".
        if let Objects::All {
            zone: Zone::Exile,
            filter,
        } = card
        {
            let spell = match kind {
                Some(kind) => self.spell_of(vec![kind]),
                None => "a spell".to_owned(),
            };
            let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
            return if let Some((head, tail)) = cards.split_once(" with ") {
                format!("{spell} from among {head} in exile with {tail}")
            } else {
                format!("{spell} from among {cards} in exile")
            };
        }
        let named = super::commanders::offered(card).unwrap_or_else(|| self.objects(card));
        // "At the beginning of your end step, ... you may cast this card from your graveyard."
        if card == Objects::This && self.in_graveyard && !self.said_buried {
            return format!("{named} from your graveyard");
        }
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

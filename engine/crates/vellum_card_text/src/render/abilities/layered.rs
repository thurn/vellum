//! The sentence of a static ability's continuous effect ([`LayerSpec`]).

use super::{Ctx, Kind, Part};
use crate::continuous::{LayerSpec, Modification};
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::ids::Zone;
use crate::render::protection::SaidBy;
use crate::render::words::keywords;
use crate::render::words::{list, ordinal, with_article};
use crate::{CastNumber, Filter};

/// "The first spell you cast each turn", of an ability that gives an ability to that spell alone.
fn nth_spell_you_cast(layer: &LayerSpec) -> Option<String> {
    let (Objects::Everywhere(Filter::All(parts)), [Modification::GrantToCards(_)]) =
        (layer.affected, layer.modifications)
    else {
        return None;
    };
    let (yours, on_stack) = (Filter::Whose(&Players::You), Filter::InZone(Zone::Stack));
    let mut others = (parts.iter()).filter(|&&part| part != yours && part != on_stack);
    let (Some(Filter::SpellCastOrdinalThisTurn(number)), None) = (others.next(), others.next())
    else {
        return None;
    };
    if !(parts.contains(&yours) && parts.contains(&on_stack)) {
        return None;
    }
    match number {
        CastNumber::ByCaster(n) => Some(format!("the {} spell you cast each turn", ordinal(*n))),
        CastNumber::ByCasterPaidFrom(n, subtype) => Some(format!(
            "the {} spell you cast each turn that mana from {} was spent to cast",
            ordinal(*n),
            with_article(subtype.name()),
        )),
        _ => None,
    }
}

impl Ctx {
    /// The objects `layer` affects, as the subject of its sentence, and whether they are plural.
    #[allow(clippy::too_many_lines, reason = "one arm per kind of set")]
    fn layered_subject(&mut self, layer: &LayerSpec) -> (String, bool) {
        let counts_its_own =
            (layer.modifications.iter()).any(crate::render::modify::counts_its_own);
        // "Each other creature you control that's a Zombie or Mutant", where the card says each.
        let each_other = self.says_each() && matches!(layer.affected, Objects::Other(_));
        if let Some(each) = self.each_by_own_value(layer.affected, layer.modifications) {
            (each, false)
        } else if let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = layer.affected
            && !counts_its_own
            && !each_other
            && crate::render::references::mentions_owner(filter)
        {
            (
                format!(
                    "other {}",
                    self.every_object(Zone::Battlefield, filter, true)
                ),
                true,
            )
        } else if layer.affected == crate::effect::build::permanents(crate::effect::build::land())
            && let [Modification::AddSubtypeWord(word)] = layer.modifications
            && word.read(&self.words).card_type() == crate::Types::LAND
        {
            ("each land".to_owned(), false)
        } else if layer.affected == Objects::Pair && only_abilities(layer.modifications) {
            // "Both creatures have flying", where a change to size is said of "each of those
            // creatures".
            ("both creatures".to_owned(), true)
        } else if let Some(one) = self.the_only_one(layer) {
            (one, false)
        } else if let Some(each) = self.each_of_either_subtype(layer.affected) {
            (each, false)
        } else if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        }
        | Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = layer.affected
            && (counts_its_own || each_other)
        {
            // "Each non-Human creature you control gets +1/+1 for each of its creature types", and
            // "each other creature you control has hexproof from each of its colors".
            let kind = Kind::Permanent;
            let each = if matches!(layer.affected, Objects::Other(_)) {
                "each other"
            } else {
                "each"
            };
            (
                format!("{each} {}", self.noun(filter, kind).singular(kind)),
                false,
            )
        } else if let Objects::Everywhere(filter) = layer.affected
            && let Some(zone) = crate::render::filters::zone_of(filter)
            && matches!(
                layer.modifications,
                [Modification::GrantRetrace
                    | Modification::GrantDredge(_)
                    | Modification::GrantMiracle(_)
                    | Modification::LoseAllAbilities]
            )
        {
            // A retrace, dredge or miracle grant says its cards in the plural, as Six's "nonland
            // permanent cards in your graveyard have retrace", Wrenn and Six's emblem's
            // "Instant and sorcery cards in your graveyard have retrace" and The Necrobloom's "Land
            // cards in your graveyard have dredge 2" do.
            let card = Kind::Card(Some(zone));
            let cards = self.noun(filter, card).every(card, true);
            let cards = if zone == Zone::Graveyard && !cards.contains("graveyard") {
                format!("{cards} in graveyards")
            } else {
                cards
            };
            (cards, true)
        } else if let Some(one) = nth_spell_you_cast(layer) {
            (one, false)
        } else if let Objects::Everywhere(Filter::All(
            &[
                Filter::AnyOf(
                    &[
                        Filter::All(
                            &[
                                Filter::Not(&Filter::Types(crate::Types::LAND)),
                                Filter::InZone(Zone::Battlefield),
                            ],
                        ),
                        Filter::All(
                            &[
                                Filter::Types(crate::Types::PERMANENT),
                                Filter::InZone(Zone::Stack),
                            ],
                        ),
                    ],
                ),
                Filter::Whose(&crate::Players::You),
            ],
        )) = layer.affected
        {
            (
                "nonland permanents you control and permanent spells you control".to_owned(),
                true,
            )
        } else if let Objects::Everywhere(filter) = layer.affected
            && crate::render::filters::zone_of(filter) == Some(Zone::Stack)
            && matches!(layer.modifications, [Modification::GrantToCards(_)])
        {
            // "Sliver spells you cast have cascade": the ability matters only as a spell is cast.
            let spells = self.noun(filter, Kind::Spell).every(Kind::Spell, true);
            // "Enchantment spells you cast from your hand": yours in both ways, as a spell cast
            // from another player's hand is not.
            let from_your_hand = "that were cast from their owners' hands you own and control";
            let spells = spells.replace(from_your_hand, "you cast from your hand");
            (spells.replace("you control", "you cast"), true)
        } else if let Objects::Everywhere(filter) = layer.affected
            && let Some(zone) = crate::render::filters::zone_of(filter)
            && matches!(
                layer.modifications,
                [Modification::GrantFlashback { .. }
                    | Modification::GrantJumpStart
                    | Modification::GrantEscapeFor(_)
                    | Modification::GrantEscapeAt { .. }
                    | Modification::GrantBeamMeUp { .. }
                    | Modification::GrantMiracleReduced(_)
                    | Modification::GrantToCards(_)
                    | Modification::GrantEncoreForManaValue]
            )
        {
            // "Each non-Lesson instant and sorcery card in your graveyard has flashback" and "Each
            // artifact card in your graveyard has unearth {1}{B}{R}".
            let card = Kind::Card(Some(zone));
            let each = self.noun(filter, card).every(card, false);
            (format!("each {each}"), false)
        } else if let Objects::Everywhere(filter) = layer.affected
            && crate::render::filters::zone_of(filter) == Some(Zone::Stack)
        {
            // "Instant and sorcery spells you control have lifelink".
            (
                self.noun(filter, Kind::Spell).every(Kind::Spell, true),
                true,
            )
        } else {
            let who = self.modified_objects(layer.affected);
            // "Other creatures" are said together.
            let plural = self.is_plural(layer.affected)
                || (matches!(layer.affected, Objects::Other(_)) && who.starts_with("other "));
            (who, plural)
        }
    }

    /// "That creature gets +3/+1", where the condition is that you control exactly one of the
    /// permanents the ability affects.
    fn the_only_one(&mut self, layer: &LayerSpec) -> Option<String> {
        let Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: counted,
            }),
            Comparison::Equal,
            Amount::Fixed(1),
        )) = layer.condition
        else {
            return None;
        };
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = layer.affected
        else {
            return None;
        };
        let parts = |filter: crate::Filter| {
            let parts = filter.conjunction().unwrap_or_default();
            (parts.iter().copied())
                .filter(|&part| part != crate::Filter::InZone(Zone::Battlefield))
                .collect::<Vec<_>>()
        };
        let affected = parts(filter);
        let [
            kind @ crate::Filter::Types(_),
            crate::Filter::Whose(Players::You),
        ] = affected[..]
        else {
            return None;
        };
        if parts(counted) != affected {
            return None;
        }
        let noun = self.noun(kind, Kind::Permanent).singular(Kind::Permanent);
        Some(format!("that {noun}"))
    }

    /// What a static ability's continuous effect does to its affected objects
    /// ([CR 611.3](https://yawgatog.com/resources/magic-rules/#R6113)).
    pub(in crate::render) fn layered(&mut self, layer: &LayerSpec) -> String {
        let said = self.layered_sentence(layer);
        match crate::render::protection::doesnt_remove(layer.modifications) {
            Some(spared) => format!("{said}. {spared}"),
            None => said,
        }
    }

    #[allow(
        clippy::too_many_lines,
        reason = "joins consecutive modification predicates in one pass"
    )]
    fn layered_sentence(&mut self, layer: &LayerSpec) -> String {
        // Oracle text says an effect on your creatures wherever they are in two sentences, as
        // Leyline of Transformation does.
        let yours = crate::Filter::All(&[
            crate::Filter::Types(crate::Types::CREATURE),
            crate::Filter::Whose(&crate::effect::Players::You),
        ]);
        if layer.affected == Objects::Everywhere(yours) {
            let permanents = LayerSpec {
                affected: crate::effect::build::permanents(yours),
                ..*layer
            };
            return format!(
                "{}. The same is true for creature spells you control and creature cards you own \
                 that aren't on the battlefield",
                self.layered(&permanents)
            );
        }
        // Celestial Dawn says so of every nonland object.
        let nonland = crate::Filter::All(&[
            crate::Filter::Not(&crate::Filter::Types(crate::Types::LAND)),
            crate::Filter::Whose(&crate::effect::Players::You),
        ]);
        if layer.affected == Objects::Everywhere(nonland) {
            let permanents = LayerSpec {
                affected: crate::effect::build::permanents(nonland),
                ..*layer
            };
            return format!(
                "{}. The same is true for spells you control and nonland cards you own that \
                 aren't on the battlefield",
                self.layered(&permanents)
            );
        }
        let off_battlefield = crate::Filter::All(&[
            crate::Filter::Types(crate::Types::CREATURE),
            crate::Filter::Whose(&crate::effect::Players::You),
            crate::Filter::Not(&crate::Filter::InZone(crate::ids::Zone::Battlefield)),
        ]);
        // Dune Chanter names the lands in every zone in one sentence.
        let your_lands = crate::Filter::All(&[
            crate::Filter::Types(crate::Types::LAND),
            crate::Filter::Whose(&crate::effect::Players::You),
        ]);
        // Rootpath Purifier names the lands in two zones.
        let lands_and_library = crate::Filter::All(&[
            crate::Filter::Types(crate::Types::LAND),
            crate::Filter::Whose(&crate::effect::Players::You),
            crate::Filter::AnyOf(&[
                crate::Filter::InZone(Zone::Battlefield),
                crate::Filter::InZone(Zone::Library),
            ]),
        ]);
        let (who, plural) = if layer.affected == Objects::Everywhere(lands_and_library) {
            let lands = "lands you control and land cards in your library";
            (lands.to_owned(), true)
        } else if layer.affected == Objects::Everywhere(your_lands) {
            let lands = "lands you control and land cards you own that aren't on the battlefield";
            (lands.to_owned(), true)
        } else if layer.affected == Objects::Everywhere(off_battlefield) {
            let modifies_pt = layer
                .modifications
                .iter()
                .any(|m| matches!(m, Modification::ModifyPt(..)));
            let phrase = if modifies_pt {
                "creature spells you control and creature cards you own in any zone other than \
                 the battlefield or the stack"
            } else {
                "creature cards you own that aren't on the battlefield"
            };
            (phrase.to_owned(), true)
        } else {
            self.layered_subject(layer)
        };
        // A static ability reads back the name its permanent chose as it entered: "lands your
        // opponents control with the chosen name". An instruction says "with that name" instead.
        let that_name = crate::render::chosen::filter(crate::ChosenKind::CardName);
        let who = who.replace(that_name, "with the chosen name");
        // "Basic lands of the first chosen type are the second chosen type."
        let gives_second = layer.modifications.iter().any(|m| {
            matches!(m, Modification::Chosen { kind, .. }
                if *kind == crate::ChosenKind::SecondBasicLandType)
        });
        let who = if gives_second {
            who.replace("of the chosen type", "of the first chosen type")
        } else {
            who
        };
        // "Other creatures you control get -1/-1", beside an ability of the same Aura about the
        // creature it enchants, as Vampirism says.
        let who = match who.strip_suffix(" other than enchanted creature") {
            Some(group) if plural => format!("other {group}"),
            _ => who,
        };
        if let Some(text) = self
            .becomes_artifact_creature(layer)
            .or_else(|| crate::render::lingering::artifacts_awaken(layer))
            .or_else(|| self.host_becomes_creature(layer))
        {
            return text;
        }
        // "Lose all land types and abilities, and they gain "{T}: Add one mana of any color."", as
        // Alpine Moon says.
        if let [
            Modification::LoseLandTypes,
            Modification::LoseAllAbilities,
            Modification::Grant(ix),
        ] = *layer.modifications
        {
            let granted = self.granted(ix);
            return if plural {
                format!("{who} lose all land types and abilities, and they gain {granted}")
            } else {
                format!("{who} loses all land types and abilities, and it gains {granted}")
            };
        }
        // "All lands have "{T}: Add one mana of any color" and lose all other abilities", as
        // Toxicrene says it.
        if self.says_losses_last()
            && let [Modification::LoseAllAbilities, Modification::Grant(ix)] = *layer.modifications
        {
            // The quoted ability is inside the sentence, so it ends with no period of its own.
            let granted = self.granted(ix).replace(".\"", "\"");
            let (has, loses) = if plural {
                ("have", "lose")
            } else {
                ("has", "loses")
            };
            return format!("{who} {has} {granted} and {loses} all other abilities");
        }
        // "Enchanted creature loses all abilities and is a Citizen with base power and toughness
        // 1/1 and "{T}: Add {C}" named Humble Merchant", as Honest Work says.
        if let [
            Modification::LoseAllAbilities,
            Modification::SetSubtypeWord(word),
            Modification::SetBasePt(power, toughness),
            Modification::Grant(ix),
            Modification::SetName(name),
        ] = layer.modifications
        {
            let kind = with_article(word.read(&self.words).name());
            let base = self.base_pt(**power, **toughness);
            // The quoted ability is inside the sentence, so it ends with no period of its own.
            let granted = self.granted(*ix).replace(".\"", "\"");
            return format!(
                "{who} loses all abilities and is {kind} with {base} and {granted} named {name}"
            );
        }
        // The subject has named the object, so its own amounts say "it": "This creature gets
        // +1/+1 for each Aura attached to it".
        let saved_it = self.this_is_it;
        self.this_is_it |= layer.affected == Objects::This;
        // A granted ability on artifacts or Treasures names its holder "this artifact", not the granting card.
        let grants_artifact = matches!(
            layer.affected,
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(parts),
            } if parts.contains(&Filter::Subtype(crate::Subtype::Treasure))
                || parts.contains(&Filter::Types(crate::Types::ARTIFACT))
        ) && layer
            .modifications
            .iter()
            .any(|m| matches!(m, Modification::Grant(_)));
        let saved_this =
            grants_artifact.then(|| std::mem::replace(&mut self.this, "this artifact".to_owned()));
        // What an effect makes an Equipment is attached to an "equipped creature" (see CR 301.5a),
        // in the abilities it grants too.
        let saved_attached = self.attached;
        if layer.modifications.iter().any(|m| {
            matches!(m, Modification::AddSubtypeWord(word)
                if word.read(&self.words) == crate::Subtype::Equipment)
        }) {
            self.attached = crate::render::Attached::Equipment;
        }
        let mut clauses = Vec::new();
        let mut predicates = Vec::<String>::new();
        let mut after_keywords = false;
        let mut after_lose = false;
        // The keywords the last predicate lists, said again as one list when another joins.
        let mut listed = Vec::<String>::new();
        let mut removed = Vec::<String>::new();
        let has = if plural { "have " } else { "has " };
        let lose = if plural { "lose " } else { "loses " };
        let mut said = 0;
        for (at, &modification) in layer.modifications.iter().enumerate() {
            if at < said || self.said_by_keyword_grant(modification, layer.modifications) {
                continue;
            }
            if let Some((taken, count)) = self.taken_from_exiled(&layer.modifications[at..], has) {
                predicates.push(taken);
                (said, after_keywords, after_lose) = (at + count, false, false);
                continue;
            }
            let is = if plural { "are" } else { "is" };
            if let Some((types, count)) = self.added_types(&layer.modifications[at..], is, plural) {
                predicates.push(types);
                (said, after_keywords, after_lose) = (at + count, false, false);
                continue;
            }
            if crate::render::modify::join_loss(
                modification,
                lose,
                &mut after_lose,
                &mut removed,
                &mut predicates,
            ) {
                after_keywords = false;
                continue;
            }
            after_lose = false;
            // "has haste and ward {1}": a granted ability directly after the keywords the same
            // static ability adds joins their list instead of repeating the verb.
            let together = if let Modification::Grant(ix) = modification {
                self.granted_together(ix, layer.modifications.get(at + 1))
            } else {
                None
            };
            if together.is_some() {
                said = at + 2;
            }
            if let (Modification::Grant(ix), true) = (modification, after_keywords) {
                listed.push(together.clone().unwrap_or_else(|| self.granted(ix)));
                if let Some(last) = predicates.last_mut() {
                    *last = format!("{has}{}", list(&listed, "and"));
                    after_keywords = false;
                    continue;
                }
            }
            let part = match together {
                Some(together) => Part::Predicate(format!("{has}{together}")),
                None => self.layered_part(modification, &who, plural),
            };
            // "has deathtouch and haste": keywords added by two parts, in the order Oracle
            // prints them rather than the order of the keyword bits, share one verb.
            if after_keywords
                && let Modification::AddKeywords(set) = modification
                && let Some(last) = predicates.last_mut()
            {
                listed.extend(keywords(set));
                *last = format!("{has}{}", list(&listed, "and"));
                continue;
            }
            // "Has flying, lifelink, and protection from Vampires."
            if after_keywords
                && matches!(modification, Modification::AddProtection(_))
                && let Part::Predicate(predicate) = &part
                && let Some(last) = predicates.last_mut()
            {
                // Each keyword is an item of the list, not the two or three as one.
                if let Modification::AddKeywords(set) = layer.modifications[at - 1]
                    && listed.len() == 1
                {
                    listed = keywords(set).iter().map(ToString::to_string).collect();
                }
                listed.push(predicate.strip_prefix(has).unwrap_or(predicate).to_owned());
                *last = format!("{has}{}", list(&listed, "and"));
                after_keywords = false;
                continue;
            }
            if at > 0
                && let Some(last) = predicates.last_mut()
                && self.joins_protection(layer.modifications[at - 1], modification, last)
            {
                continue;
            }
            after_keywords = matches!(modification, Modification::AddKeywords(_))
                || matches!(
                    (modification, &part),
                    (Modification::Grant(_), Part::Predicate(predicate))
                        if predicate.strip_prefix(has).is_some_and(|word| !word.starts_with('"'))
                );
            if let (true, Part::Predicate(predicate)) = (after_keywords, &part) {
                listed = vec![predicate.strip_prefix(has).unwrap_or(predicate).to_owned()];
            }
            match part {
                Part::Clause(clause) => clauses.push(clause),
                // "Gets +1/+1 for each card in your hand and each foretold card you own in exile."
                Part::Predicate(predicate) => match (predicates.last_mut(), said_twice(&predicate))
                {
                    (Some(last), Some((change, each))) if last.starts_with(change) => {
                        last.push_str(" and ");
                        last.push_str(each);
                    }
                    _ => predicates.push(predicate),
                },
            }
        }
        self.this_is_it = saved_it;
        self.attached = saved_attached;
        if let Some(this) = saved_this {
            self.this = this;
        }
        if self.where_x
            && let [has_list, gets] = &predicates[..]
            && has_list.contains(", and ")
            && gets.starts_with("gets ")
        {
            // "Has flying, lifelink, and protection from Vampires, and it gets +X/+X".
            clauses.push(format!("{who} {has_list}, and it {gets}"));
        } else if !predicates.is_empty() {
            clauses.push(format!("{who} {}", list(&predicates, "and")));
        }
        list(&clauses, "and")
    }

    /// Whether `modification` is a protection right after another, `before`, and then adds it to
    /// `said`, so that the two say the word once: "has protection from instants and from
    /// sorceries" (see CR 702.16g).
    fn joins_protection(
        &mut self,
        before: Modification,
        modification: Modification,
        said: &mut String,
    ) -> bool {
        let (Modification::AddProtection(_), Modification::AddProtection(from)) =
            (before, modification)
        else {
            return false;
        };
        let from = self.protection(from, SaidBy::Static);
        said.push_str(" and ");
        said.push_str(from.strip_prefix("protection ").unwrap_or(&from));
        true
    }
}

/// "Gets +1/+1 for " and "each card in your hand", where a predicate changes power and toughness by
/// a number of things: a second change that begins alike is joined to the first.
fn said_twice(predicate: &str) -> Option<(&str, &str)> {
    let at = predicate.find("each ")?;
    let (change, each) = predicate.split_at(at);
    change.ends_with(" for ").then_some((change, each))
}

/// Whether a continuous effect only gives keywords and protection.
fn only_abilities(modifications: &[Modification]) -> bool {
    (modifications.iter()).all(|modification| {
        matches!(
            modification,
            Modification::AddKeywords(_) | Modification::AddProtection(_)
        )
    })
}

//! The template of a resolving spell's or ability's continuous effect ([`Effect::Modify`]):
//! "it gains first strike", "gain control of target artifact", "target artifact or creature
//! loses all abilities and becomes a green Elk creature with base power and toughness 3/3".
//!
//! [`Effect::Modify`]: crate::Effect::Modify

use super::Ctx;
use super::filters::Kind;
use super::words::{
    a_types, color_words, colors, keywords, land_types, list, other_types, possessive, pt_change,
    types, with_article,
};
use crate::Behavior;
use crate::characteristics::Types;
use crate::continuous::{Duration, Modification};
use crate::effect::{Amount, Effect};
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

mod animated;
mod becoming;
mod by_amount;
mod doubled;
mod each;
mod gained;

use animated::animated_artifact_phrase;
use becoming::{becomes_a_subtype, becomes_one_thing, grants_only, part_of_becoming};
use each::becomes_a_frog;
pub(super) use gained::BANDS_WITH_OTHER;
use gained::{add_card_types, gained, gained_words};
pub(super) use gained::{hexproof_from_color, join_loss};

/// One part of the effect in words: a whole clause, or what the objects do, said after them.
enum Said {
    Clause(String),
    Predicate(String),
}

impl Ctx {
    /// Sets base stats and adds a creature type to each member of a battlefield group.
    pub(super) fn set_base_pt_and_add_creature_type(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
    ) -> Option<String> {
        let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        else {
            return None;
        };
        let [
            Modification::SetBasePt(power, toughness),
            Modification::AddSubtypeWord(word),
        ] = modifications
        else {
            return None;
        };
        let subtype = word.read(&self.words);
        if !subtype.card_type().contains(Types::CREATURE) {
            return None;
        }
        let kind = Kind::Permanent;
        let creature = self.noun(filter, kind).every(kind, false);
        let base = self.base_pt(**power, **toughness);
        let subtype = with_article(subtype.name());
        self.plural = true;
        Some(format!(
            "until end of turn, each {creature} has {base} and becomes {subtype} in addition to its other creature types"
        ))
    }

    /// "[Objects] gains your choice of double strike or trample until end of turn": an
    /// [`Effect::ModifyByChoice`](crate::Effect::ModifyByChoice).
    pub(super) fn modify_by_choice(&mut self, by: &crate::effect::ByChoice) -> String {
        let verb = if self.is_plural(by.objects) {
            "gain"
        } else {
            "gains"
        };
        let objects = self.objects(by.objects);
        let choices = self.offered_keywords(by.choices);
        let after = super::words::duration_suffix(by.duration, &self.this);
        format!("{objects} {verb} your choice of {choices}{after}")
    }

    /// [`Ctx::modify`] for an effect that lasts `duration`, whose words depend on it.
    pub(super) fn modify_lasting(
        &mut self,
        objects: Objects,
        modifications: &[Modification],
        duration: Duration,
    ) -> String {
        let varies = (modifications.iter()).any(|m| matches!(m, Modification::ModifyPtBy { .. }));
        let lasts = (duration == Duration::EndOfTurn).then_some(varies);
        let was = std::mem::replace(&mut self.lasts_turn, lasts);
        // What an effect makes an Equipment is attached to an "equipped creature" (CR 301.5),
        // in the abilities it grants too.
        let attached = self.attached;
        if modifications.iter().any(|m| {
            matches!(m, Modification::SetSubtypeWord(word)
                if word.read(&self.words) == crate::Subtype::Equipment)
        }) {
            self.attached = super::Attached::Equipment;
        }
        let mut text = self.modify(objects, modifications);
        self.attached = attached;
        self.lasts_turn = was;
        // "Gets +2/+2 and has trample for as long as ... remains tapped".
        if matches!(duration, Duration::WhileSource(bound) if bound.tapped)
            && (modifications.iter()).any(|m| matches!(m, Modification::ModifyPt(..)))
        {
            text = text.replacen(" and gains ", " and has ", 1);
        }
        // On a triggered ability, "until end of turn" follows a quoted triggered grant, so a
        // single-sentence grant drops the period before its closing quote.
        if self.trigger.is_some()
            && duration == Duration::EndOfTurn
            && let Some(inner) = text.strip_suffix(".\"")
            && !inner.contains(". ")
            && !inner.contains(": ")
        {
            text = format!("{inner}\"");
        }
        text
    }

    /// What a resolving spell's continuous effect does, its parts in one sentence with its
    /// subject once ([CR 611.2a](https://yawgatog.com/resources/magic-rules/#R6112a)).
    #[allow(clippy::too_many_lines)] // One pass over the parts of one sentence.
    pub(super) fn modify(&mut self, objects: Objects, modifications: &[Modification]) -> String {
        if let Some(text) = self.discarded_this_way_pt(objects, modifications) {
            return text;
        }
        if let Some(text) = self.keywords_and_own_size(objects, modifications) {
            return text;
        }
        if doubled::doubles_power(objects, modifications) {
            return format!("double the power of {}", self.objects(objects));
        }
        // "Gain control of target artifact" names its objects once, after the player: naming
        // them first as a subject would make the clause say "it".
        // The next instruction says "untap it" of one permanent and "untap them" of several.
        if let [Modification::Control] = modifications {
            // "For each opponent, gain control of up to one target creature that player controls",
            // of a chapter that does nothing else. Where an "untap" follows, it says the lead.
            let alone = self.ability.is_some_and(|ability| {
                ability.chapter_numbers().is_some()
                    && matches!(ability.body(), Behavior::Data(Effect::Modify { .. }))
            });
            let lead = if alone {
                self.per_lead(objects)
            } else {
                String::new()
            };
            let said = self.clause(Players::You, ("gain", "gains"), |c| {
                format!("control of {}", c.objects(objects))
            });
            self.plural = lead.is_empty() && self.is_plural(objects);
            return format!("{lead}{said}");
        }
        // "Target opponent gains control of target permanent you control", for the same reason.
        if let [Modification::ControlBy(player)] = modifications {
            let said = self.clause(**player, ("gain", "gains"), |c| {
                format!("control of {}", c.objects(objects))
            });
            self.plural = self.is_plural(objects);
            return said;
        }
        // "Each land you control becomes that type", the type an earlier sentence chose.
        if let (&[Modification::Chosen { kind, set }], Objects::All { .. }) =
            (modifications, objects)
            && self.chose == Some(kind)
        {
            let becomes = super::chosen::becomes("becomes", false, (kind, set), true);
            return format!("{} {becomes}", self.each_of(objects));
        }
        let in_block = self
            .each_in_block(objects)
            .or_else(|| self.each_with_any_keyword(objects))
            .or_else(|| self.each_of_either_subtype(objects))
            .or_else(|| self.each_targets_becoming(objects, modifications))
            .or_else(|| self.each_noncreature_artifact_becoming(objects, modifications));
        let one_at_a_time = in_block.is_some();
        let who = in_block.unwrap_or_else(|| self.modified_objects(objects));
        // "Other creatures" are said together, where "each other creature" is one at a time.
        // "For each opponent, up to one target artifact ... becomes": one target of each player. An
        // instruction after the one that names the targets says "they".
        let lead = if who.contains("target") {
            self.per_lead(objects)
        } else {
            String::new()
        };
        let plural = !one_at_a_time && lead.is_empty() && self.is_plural(objects)
            || (matches!(objects, Objects::Other(_))
                && (who.starts_with("other ") || who.starts_with("all other ")));
        if let Some(becomes) = self.becomes_aura(modifications, plural) {
            self.plural = plural;
            return format!("{who} {becomes}");
        }
        let becoming = becomes_one_thing(modifications);
        let animated = super::combined::artifact_creature_base(modifications);
        let mut clauses = Vec::new();
        let mut predicates = Vec::new();
        let mut said_becoming = false;
        let mut after_grant = false;
        let mut after_lose = false;
        // The keywords and abilities the last predicate gains, said as one list.
        let mut gains = Vec::<String>::new();
        let mut removed = Vec::<String>::new();
        let gain = if plural { "gain " } else { "gains " };
        let lose = if plural { "lose " } else { "loses " };
        let mut said = 0;
        let all_colors = self.all_five_color_protections(modifications);
        let mut said_all_colors = false;
        let mut folded_subtypes = false;
        let added_subtypes = self.animated_artifact_subtypes(animated, modifications);
        // "It becomes a 3/2 Human Faerie Rogue and gains double strike".
        let joined = self
            .joined_creature_types(modifications)
            .filter(|_| !plural);
        for (at, &modification) in modifications.iter().enumerate() {
            if at < said || self.said_by_keyword_grant(modification, modifications) {
                continue;
            }
            if let Some(base) = animated {
                if let Modification::AddTypes(_) = modification {
                    if let Some(phrase) = animated_artifact_phrase(base, &added_subtypes, plural) {
                        predicates.push(phrase);
                        folded_subtypes = true;
                        continue;
                    }
                    predicates.push(self.becomes_artifact_creature_of(objects, base, plural));
                    continue;
                }
                if let Modification::SetBasePt(..) = modification {
                    continue;
                }
                if folded_subtypes && matches!(modification, Modification::AddSubtypeWord(_)) {
                    continue;
                }
            }
            if let Some((types, count)) = self.becomes_types(objects, &modifications[at..], plural)
            {
                predicates.push(types);
                said = at + count;
                continue;
            }
            if let Some(joined) = &joined {
                if at == joined.start {
                    predicates.push(joined.text.clone());
                    said = at + joined.count;
                    continue;
                }
                if joined.says_colors && matches!(modification, Modification::SetColorWords(_)) {
                    continue;
                }
                if joined.says_protection && matches!(modification, Modification::AddProtection(_))
                {
                    continue;
                }
                if let Modification::SetBasePt(Amount::Fixed(_), Amount::Fixed(_)) = modification {
                    continue;
                }
            }
            if all_colors
                && matches!(
                    modification,
                    Modification::AddProtection(crate::Protection::ColorWords(_))
                )
            {
                if !said_all_colors {
                    let verb = if plural { "gain" } else { "gains" };
                    predicates.push(format!("{verb} protection from each color"));
                    said_all_colors = true;
                }
                continue;
            }
            if becoming && part_of_becoming(modification) {
                if !said_becoming {
                    predicates.push(self.becomes(modifications, plural));
                    said_becoming = true;
                }
                continue;
            }
            // "lose hexproof, indestructible, protection, shroud, and ward": consecutive losses
            // share one verb in the order the modifications list them.
            if join_loss(
                modification,
                lose,
                &mut after_lose,
                &mut removed,
                &mut predicates,
            ) {
                after_grant = false;
                continue;
            }
            after_lose = false;
            // "It gains haste and "[ability]"": keywords and granted abilities share one verb.
            if let (Modification::Grant(ix), true, Some(last)) =
                (modification, after_grant, predicates.last_mut())
            {
                gains.push(self.granted(ix));
                *last = format!("{gain}{}", list(&gains, "and"));
                continue;
            }
            let said_part = self.part(objects, modification, &who, plural);
            if let (
                true,
                Modification::AddKeywords(_) | Modification::HexproofFromChosenColor,
                Said::Predicate(predicate),
                Some(last),
            ) = (after_grant, modification, &said_part, predicates.last_mut())
            {
                gains.extend(gained_words(modification, predicate, gain));
                *last = format!("{gain}{}", list(&gains, "and"));
                continue;
            }
            after_grant = matches!(
                modification,
                Modification::Grant(_)
                    | Modification::AddKeywords(_)
                    | Modification::HexproofFromChosenColor
            );
            match said_part {
                Said::Clause(clause) => clauses.push(clause),
                Said::Predicate(predicate) => {
                    if after_grant {
                        gains = gained_words(modification, &predicate, gain);
                    }
                    predicates.push(predicate);
                }
            }
        }
        if !predicates.is_empty() {
            // "Up to two target creatures each get +1/+0": what several targets get, each
            // gets. "Any number of target creatures each gain double strike", though a
            // counted few just "gain" it.
            let each = if animated.is_none()
                && lead.is_empty()
                && let Objects::Target(n) = objects
                && self.target_is_plural(n)
                && !gained::by_the_targets_x(self.targets.get(n.index()), modifications)
                && (!grants_only(modifications)
                    || modifications
                        .iter()
                        .any(|m| matches!(m, Modification::Grant(_)))
                    || (self.targets.get(n.index()))
                        .is_some_and(|spec| spec.count == u8::MAX || spec.up_to_amount.is_some()))
            {
                " each"
            } else {
                ""
            };
            // Here several targets said before are the subject, not the object.
            let they = who.replace("them", "they");
            let is_them = super::named::unmarked(&who) == "them";
            let subject = if is_them { &they } else { &who };
            clauses.insert(
                0,
                format!("{lead}{subject}{each} {}", list(&predicates, "and")),
            );
        }
        self.plural = plural;
        list(&clauses, "and")
    }

    /// "Becomes a green Elk creature with base power and toughness 3/3": the type, color,
    /// subtype and base power and toughness parts of one effect said together, as a card
    /// says them ([CR 205.1a](https://yawgatog.com/resources/magic-rules/#R2051a)): "the new
    /// card type(s) replaces any existing card types".
    fn becomes(&mut self, modifications: &[Modification], plural: bool) -> String {
        let mut words = Vec::new();
        let mut base = None;
        for &modification in modifications {
            match modification {
                Modification::SetColorWords(set) => {
                    words.push(color_words(set.read(&self.words)));
                }
                Modification::SetSubtypeWord(word) => {
                    words.push(word.read(&self.words).name().to_owned());
                }
                Modification::SetBasePt(power, toughness) => base = Some((*power, *toughness)),
                Modification::Control
                | Modification::AddTypes(_)
                | Modification::AddSupertypes(_)
                | Modification::RemoveSupertypes(_)
                | Modification::RemoveSubtype(_)
                | Modification::RemoveTypes(_)
                | Modification::SetTypes(_)
                | Modification::AddSubtypeWord(_)
                | Modification::SetLandTypeWords(_)
                | Modification::AddKeywords(_)
                | Modification::Grant(_)
                | Modification::DefinePt { .. }
                | Modification::ModifyPt(..)
                | Modification::ModifyPtLarge(..)
                | Modification::MultiplyPt { .. }
                | Modification::ModifyPtBy { .. }
                | Modification::LoseAllAbilities
                | Modification::LoseNonManaAbilities
                | Modification::LoseCreatureTypes
                | Modification::LoseLandTypes
                | Modification::LoseAbility(_)
                | Modification::LoseKeywords(_)
                | Modification::LoseProtectionFrom(_)
                | Modification::LoseProtection
                | Modification::LoseBandsWithOther
                | Modification::LoseWard
                | Modification::LoseLandwalk
                | Modification::CantHaveKeywords(_)
                | Modification::AddColorWords(_)
                | Modification::Chosen { .. }
                | Modification::SwitchPt
                | Modification::AddProtection(_)
                | Modification::GrantEscape
                | Modification::HexproofFromChosenColor
                | Modification::ColorOfManaProduced
                | Modification::HexproofFromOwnColors
                | Modification::GrantRetrace
                | Modification::GrantJumpStart
                | Modification::GrantEscapeFor(_)
                | Modification::GrantEscapeAt { .. }
                | Modification::GrantBeamMeUp { .. }
                | Modification::GrantMiracle(_)
                | Modification::GrantMiracleReduced(_)
                | Modification::BorrowKeywords { .. }
                | Modification::BorrowProtection(_)
                | Modification::BorrowColorProtection(_)
                | Modification::GrantDredge(_)
                | Modification::GrantMayhem
                | Modification::AddEveryBasicLandType
                | Modification::AddEveryNonbasicLandType
                | Modification::AddEveryLandType
                | Modification::GrantFlashback { .. }
                | Modification::GrantToCards(_)
                | Modification::GrantEncoreForManaValue
                | Modification::SetName(_)
                | Modification::AllNames(_)
                | Modification::CopyEntryChoice
                | Modification::ReadColorWordsAsChosen
                | Modification::ControlBy(_)
                | Modification::ControlledByMonarch
                | Modification::SetBasePower(_)
                | Modification::SetBaseToughness(_)
                | Modification::AddEveryCreatureType
                | Modification::CopyCreatureTypesFrom(_)
                | Modification::GrantOthers
                | Modification::Lend(_) => {}
            }
        }
        // "Loses all abilities and becomes a blue Frog with base power and toughness 1/1":
        // the creature type says it is a creature.
        let frog = becomes_a_frog(modifications);
        for &modification in modifications {
            if let Modification::SetTypes(set) = modification
                && !(frog && set == crate::Types::CREATURE)
            {
                words.push(types(set).join(" "));
            }
        }
        let verb = if plural { "become" } else { "becomes" };
        let mut text = format!("{verb} {}", with_article(&words.join(" ")));
        if let Some((power, toughness)) = base {
            text = format!("{text} with {}", self.base_pt(power, toughness));
        }
        text
    }

    /// One part of the effect, said of `who`.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a phrase per modification.
    fn part(
        &mut self,
        objects: Objects,
        modification: Modification,
        who: &str,
        plural: bool,
    ) -> Said {
        let verb =
            |single: &'static str, several: &'static str| if plural { several } else { single };
        Said::Predicate(match modification {
            Modification::Control => {
                return Said::Clause(self.clause(Players::You, ("gain", "gains"), |c| {
                    format!("control of {}", c.objects(objects))
                }));
            }
            Modification::DefinePt { power, toughness } => {
                let mut sides = Vec::new();
                if let Some(power) = power {
                    sides.push(format!("power becomes {}", self.amount(*power)));
                }
                if let Some(toughness) = toughness {
                    sides.push(format!("toughness becomes {}", self.amount(*toughness)));
                }
                return Said::Clause(format!("{} {}", possessive(who), sides.join(" and its ")));
            }
            Modification::SwitchPt => {
                return Said::Clause(format!("switch {} power and toughness", possessive(who)));
            }
            Modification::AddTypes(set) => add_card_types(set, plural),
            // "It's legendary", as In Bolas's Clutches says.
            Modification::AddSupertypes(set) => {
                let set = super::words::supertypes(set).join(" ");
                format!("{} {set}", verb("is", "are"))
            }
            Modification::RemoveSupertypes(set) => {
                let set = super::words::supertypes(set).join(" ");
                format!("{} {set}", verb("isn't", "aren't"))
            }
            Modification::RemoveSubtype(set) => {
                format!("{} {}", verb("isn't", "aren't"), with_article(set.name()))
            }
            Modification::RemoveTypes(set) => {
                format!("{} {}", verb("isn't", "aren't"), a_types(set))
            }
            // "Becomes a land" says that the other card types go (CR 205.1a): "the new card
            // type(s) replaces any existing card types".
            Modification::SetTypes(set) => {
                format!("{} {}", verb("becomes", "become"), a_types(set))
            }
            Modification::AddSubtypeWord(word) => {
                let subtype = word.read(&self.words);
                format!(
                    "{} {} in addition to its other {}",
                    verb("becomes", "become"),
                    with_article(subtype.name()),
                    other_types(subtype)
                )
            }
            Modification::SetLandTypeWords(set) => format!(
                "{} {}",
                verb("becomes", "become"),
                land_types(set.read(&self.words), plural)
            ),
            Modification::SetSubtypeWord(word) => {
                format!(
                    "{} {}",
                    verb("becomes", "become"),
                    with_article(word.read(&self.words).name())
                )
            }
            Modification::AddKeywords(set) => {
                format!("{} {}", verb("gains", "gain"), list(&keywords(set), "and"))
            }
            Modification::AddProtection(from) => {
                format!(
                    "{} {}",
                    verb("gains", "gain"),
                    self.protection(from, super::protection::SaidBy::Resolving)
                )
            }
            Modification::Grant(ix) | Modification::GrantToCards(ix) => {
                format!("{} {}", verb("gains", "gain"), self.granted(ix))
            }
            Modification::GrantEscape
            | Modification::GrantRetrace
            | Modification::GrantJumpStart
            | Modification::GrantEscapeFor(_)
            | Modification::GrantEscapeAt { .. }
            | Modification::GrantEncoreForManaValue
            | Modification::GrantBeamMeUp { .. }
            | Modification::GrantMiracle(_)
            | Modification::GrantMiracleReduced(_)
            | Modification::BorrowKeywords { .. }
            | Modification::BorrowProtection(_)
            | Modification::BorrowColorProtection(_)
            | Modification::GrantDredge(_)
            | Modification::GrantMayhem
            | Modification::AddEveryBasicLandType
            | Modification::AddEveryNonbasicLandType
            | Modification::AddEveryLandType
            | Modification::AddEveryCreatureType
            | Modification::CopyCreatureTypesFrom(_) => {
                format!("{} {}", verb("gains", "gain"), gained(modification))
            }
            Modification::GrantOthers => {
                format!("{} this card's other abilities", verb("gains", "gain"))
            }
            Modification::GrantFlashback { cost } => {
                format!("{} {}", verb("gains", "gain"), super::lent::flashback(cost))
            }
            Modification::SetName(name) => format!("{} named {name}", verb("is", "are")),
            // Only a static ability adds the names of all cards of a kind (`abilities`).
            Modification::AllNames(_) => format!("{} more names", verb("has", "have")),
            Modification::CopyEntryChoice => {
                format!(
                    "{} a copy of {}",
                    verb("is", "are"),
                    self.chosen_permanent()
                )
            }
            Modification::ControlledByMonarch => {
                return Said::Clause(format!(
                    "the monarch gains control of {}",
                    self.objects(objects)
                ));
            }
            Modification::ControlBy(player) => {
                return Said::Clause(self.clause(*player, ("gain", "gains"), |c| {
                    format!("control of {}", c.objects(objects))
                }));
            }
            Modification::SetBasePower(power) => {
                format!("{} {}", verb("has", "have"), self.base_power(*power))
            }
            Modification::SetBaseToughness(toughness) => {
                format!(
                    "{} {}",
                    verb("has", "have"),
                    self.base_toughness(*toughness)
                )
            }
            Modification::Lend(lent) => format!("{} {}", verb("gains", "gain"), self.lent(lent)),
            Modification::ModifyPt(p, t) => format!("{} {}", verb("gets", "get"), pt_change(p, t)),
            Modification::ModifyPtLarge(p, t) => {
                format!("{} {}", verb("gets", "get"), pt_change(p, t))
            }
            Modification::MultiplyPt {
                factor,
                power,
                toughness,
            } => {
                // "The power and toughness of each creature you control".
                let of = if let Objects::All { .. } = objects {
                    self.each_of(objects)
                } else {
                    who.to_owned()
                };
                return Said::Clause(doubled::multiplied(factor, (power, toughness), &of));
            }
            Modification::ModifyPtBy {
                power,
                toughness,
                signs,
            } => {
                format!(
                    "{} {}",
                    verb("gets", "get"),
                    self.pt_by(*power, *toughness, signs)
                )
            }
            Modification::LoseAllAbilities => format!("{} all abilities", verb("loses", "lose")),
            Modification::LoseNonManaAbilities => {
                format!(
                    "{} all abilities except mana abilities",
                    verb("loses", "lose")
                )
            }
            Modification::LoseLandTypes => format!("{} all land types", verb("loses", "lose")),
            Modification::LoseCreatureTypes => {
                format!("{} all creature types", verb("loses", "lose"))
            }
            Modification::LoseAbility(ix) => {
                format!("{} {}", verb("loses", "lose"), self.own_ability(ix))
            }
            Modification::LoseKeywords(set) => {
                format!("{} {}", verb("loses", "lose"), list(&keywords(set), "and"))
            }
            Modification::LoseProtection => format!("{} protection", verb("loses", "lose")),
            Modification::LoseProtectionFrom(set) => self.loses_protection_from(set, plural),
            Modification::LoseWard => format!("{} ward", verb("loses", "lose")),
            Modification::LoseLandwalk => {
                format!("{} all landwalk abilities", verb("loses", "lose"))
            }
            Modification::LoseBandsWithOther => {
                format!("{} {BANDS_WITH_OTHER}", verb("loses", "lose"))
            }
            // "Creatures your opponents control lose first strike and can't have or gain first
            // strike", as Archetype of Courage says.
            Modification::CantHaveKeywords(set) => {
                format!("can't have or gain {}", list(&keywords(set), "and"))
            }
            Modification::SetColorWords(set) => {
                format!(
                    "{} {}",
                    verb("becomes", "become"),
                    color_words(set.read(&self.words))
                )
            }
            Modification::AddColorWords(set) => format!(
                "{} {} in addition to its other colors",
                verb("becomes", "become"),
                list(&colors(set.read(&self.words)), "and")
            ),
            // Only a static ability says it, in the same words.
            Modification::ReadColorWordsAsChosen => {
                return Said::Clause(super::chosen::COLOR_WORDS.to_owned());
            }
            Modification::ColorOfManaProduced => {
                format!("{} that color", verb("becomes", "become"))
            }
            Modification::HexproofFromChosenColor => {
                let color = if self.chose == Some(crate::ChosenKind::Color) {
                    "that color"
                } else {
                    "the color of your choice"
                };
                format!("{} hexproof from {color}", verb("gains", "gain"))
            }
            Modification::HexproofFromOwnColors => {
                format!(
                    "{} {}",
                    verb("gains", "gain"),
                    hexproof_from_color(modification)
                )
            }
            Modification::Chosen { kind, set } => {
                let earlier = self.chose == Some(kind);
                super::chosen::becomes(verb("becomes", "become"), plural, (kind, set), earlier)
            }
            Modification::SetBasePt(power, toughness) => {
                format!(
                    "{} {}",
                    verb("has", "have"),
                    self.base_pt(*power, *toughness)
                )
            }
        })
    }
}

/// `text`, what an effect does, with its `duration` where Oracle text says it. `after` is the
/// duration as it reads after the effect.
pub(super) fn with_duration(
    text: &str,
    modifications: &[Modification],
    duration: Duration,
    after: &str,
) -> String {
    if let Some(text) =
        super::lent::spending_after_duration(text, modifications, |gains| format!("{gains}{after}"))
    {
        return text;
    }
    // "Until end of turn, target creature gains trample and gets +1/+0 for each card ...":
    // after the count the duration would read as part of it.
    let counted_after_keywords = duration == Duration::EndOfTurn
        && matches!(
            modifications,
            [
                Modification::AddKeywords(_),
                Modification::ModifyPtBy { .. }
            ]
        )
        && text.contains(" for each ");
    // "Until end of turn, target creature you control gains "{0}: ..." Only you may activate this
    // ability.": the sentence after the quotation marks is the last one.
    let sentence_after_quote = duration == Duration::EndOfTurn && text.ends_with("ability.");
    if counted_after_keywords || sentence_after_quote || duration_leads(modifications, duration) {
        let until = if duration == Duration::UntilYourNextTurn {
            "until your next turn"
        } else {
            "until end of turn"
        };
        return format!("{until}, {text}");
    }
    if let Some((change, amount)) = text.split_once(", where ") {
        return format!("{change}{after}, where {amount}");
    }
    // Oracle puts the duration before a count: "gets +1/+1 until end of turn for each creature
    // you control".
    if let [_] = modifications
        && !text.contains('"')
        && let Some((change, counted)) = text.split_once(" for each ")
    {
        return format!("{change}{after} for each {counted}");
    }
    format!("{text}{after}")
}

/// Whether an effect changes power or toughness, or sets the base ones, by an amount worked out
/// as it resolves.
pub(super) fn sizes_vary(modifications: &[Modification]) -> bool {
    modifications.iter().any(|modification| {
        let set = match modification {
            Modification::SetBasePt(power, toughness) => Some((*power, *toughness)),
            _ => None,
        };
        set.is_some_and(|(power, toughness)| {
            !matches!(power, Amount::Fixed(_)) || !matches!(toughness, Amount::Fixed(_))
        }) || (modification.pt_amounts().into_iter())
            .flat_map(|(power, toughness)| [power, toughness])
            .flatten()
            .any(|amount| !matches!(amount, Amount::Fixed(_)))
    })
}

fn counts_type_words(modifications: &[Modification]) -> bool {
    (modifications.iter()).any(|modification| {
        matches!(
            modification.pt_amounts(),
            Some((Some(Amount::TypeWordCount(_)), _))
        )
    })
}

/// Whether the duration of an effect goes before it, because what a permanent becomes and what
/// it gains are both long: "Until end of turn, target creature you control becomes a Citizen
/// with base power and toughness 1/1 and gains hexproof."
fn duration_leads(modifications: &[Modification], duration: Duration) -> bool {
    let has = |part: fn(&Modification) -> bool| modifications.iter().any(part);
    let gains = has(|m| matches!(m, Modification::AddKeywords(_)));
    // "Until end of turn, target creature you control becomes a blue Dragon Illusion with base
    // power and toughness 4/4, loses all abilities, and gains flying."
    let becomes_another = has(|m| matches!(m, Modification::SetSubtypeWord(_)))
        && has(|m| matches!(m, Modification::SetBasePt(..)))
        && has(|m| matches!(m, Modification::LoseAllAbilities));
    match duration {
        // "Until end of turn, target creature becomes an artifact ... and gains
        // indestructible" and "Until end of turn, Angels you control gain "{T}: ...""
        Duration::EndOfTurn => {
            gains && (becomes_another || becomes_a_subtype(modifications)
                || has(|m| matches!(m, Modification::AddTypes(_))))
                // "Until end of turn, creatures you control have base power and toughness
                // X/X, where X is ...".
                || matches!(modifications, [Modification::SetBasePt(..)])
                    && sizes_vary(modifications)
                // "Until end of turn, target non-Brushwagg creature gets +1/+1 for each
                // supertype, card type, and subtype it has": after "it has" the duration would
                // read as part of it.
                || counts_type_words(modifications)
        }
        // "Until your next turn, creatures target player controls have base power and
        // toughness 1/1."
        Duration::UntilYourNextTurn => matches!(modifications, [Modification::SetBasePt(..)]),
        _ => false,
    }
}

/// Whether `modification` raises each permanent by the number of its own creature types or colors,
/// of its own attacks this turn, of the mana symbols in its own mana cost, or of what is attached
/// to it, or gives each protection from its own colors, which a card says of "each" permanent.
pub(super) fn counts_its_own(modification: &Modification) -> bool {
    if let Modification::AddProtection(crate::Protection::ColorsOf(Objects::Those))
    | Modification::HexproofFromOwnColors = modification
    {
        return true;
    }
    let Some((power, toughness)) = modification.pt_amounts() else {
        return false;
    };
    let mut found = false;
    for amount in [power, toughness].into_iter().flatten() {
        amount.walk(&mut |node| {
            found |= matches!(
                node,
                crate::Node::Amount(
                    Amount::CreatureTypesOf(Objects::Those)
                        | Amount::ColorsOf(Objects::Those)
                        | Amount::AttacksThisTurn(Objects::Those)
                        | Amount::ManaSymbols {
                            objects: Objects::Those,
                            ..
                        }
                ) | crate::Node::Filter(Filter::AttachedTo(Objects::Those))
            );
        });
    }
    found
}

//! The templates of an ability's parts: its cost ([`Cost`]), its trigger ([`Trigger`]),
//! what a static ability does to objects ([`LayerSpec`]), a replacement ([`Replacement`]),
//! and the whole ability as one paragraph. A rule change's template is in `rules.rs`.

use super::Ctx;
use super::designations::roman;
use super::filters::Kind;
use super::words::{
    a_types, capitalized, colors, keywords, land_types, list, mana_text, other_types, plural_types,
    possessive, pt_change, sentence, supertypes, types, with_article,
};
use crate::ability::{Ability, AbilityKind, Behavior};
use crate::characteristics::Keywords;
use crate::continuous::{LayerSpec, Modification, Replacement, Rewrite};
use crate::cost::{CastingKind, Cost, CostPart, ESCAPE_EXILES, Measure};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects};
use crate::filter::Filter;
use crate::ids::ZoneSet;
use crate::index::GrantIx;
use crate::prelude::{exists, this_card_in_graveyard};
use crate::trigger::{Subject, TriggerEvent};
mod backup;
mod commander;
mod companion;
pub(super) mod counters;
mod craft;
mod cycling;
mod dies;
mod encore;
mod entry;
mod exert;
pub(in crate::render) mod firebending;
mod gift;
pub use entry::render_uncountered;
pub use gift::render_gift;
mod granted;
mod graveyard_returns;
mod growth;
mod hideaway;
pub(super) mod keywords;
mod layered;
mod modal;
pub(super) use modal::mode_of_shared;
mod permanent_costs;
mod said;
mod soulbond;
pub(super) use commander::says_the_next;
pub(super) use entry::{fabricate_choice, may_add_counter_clauses, processes_as_it_enters};
pub(super) use firebending::firebending_label;
pub(super) use permanent_costs::{blitz_line, cast_self_using, permissions_using, warp_line};
pub(super) use said::removes_its_source;
use said::{keyword_prefix, limit_keyword, returns_itself, saying_x};

/// What [`Modification::GrantMayhem`] gives a card, as Oracle text says it.
const GRANTED_MAYHEM: &str = "mayhem. The mayhem cost is equal to its mana cost";

impl Ctx {
    /// One ability as its paragraph of rules text, each clause a sentence.
    pub(super) fn paragraph(&mut self, ability: &Ability) -> String {
        // The text of an ability that works only in a graveyard (CR 113.6b) calls its card
        // this card, as in "return this card from your graveyard to the battlefield".
        let away = ability.zones() == ZoneSet::GRAVEYARD && !self.in_graveyard;
        let this = away.then(|| std::mem::replace(&mut self.this, "this card".to_owned()));
        self.in_graveyard |= away;
        self.x_is = None;
        self.where_x = ability.says_where_x();
        self.recipient_first = ability.says_recipient_first();
        self.defender_named = false;
        let wording = std::mem::replace(
            &mut self.wording,
            (self.recorded.take()).or_else(|| self.face?.wording_of(ability)),
        );
        let full = self.wording.filter(|w| w.uses_short_name()).map(|_| {
            let short = commander::short_name(&self.this).to_owned();
            std::mem::replace(&mut self.this, short)
        });
        let named = self.named_objects.take();
        let written = std::mem::take(&mut self.joins_written);
        self.instead = self.instead_place(ability);
        let mut text = self.paragraph_here(ability);
        text = self.targets_each_mutation(ability, text);
        (self.where_x, self.recipient_first) = (false, false);
        self.instead = None;
        if let Some(x) = self.x_is.take() {
            text = saying_x(&text, &x);
        }
        let text = self.apply_designation(ability, text);
        let text = self.as_the_sentence_names(self.reworded(text));
        self.named_objects.replace(named);
        (self.wording, self.joins_written) = (wording, written);
        if let Some(full) = full {
            self.this = full;
        }
        if let Some(this) = this {
            (self.this, self.in_graveyard) = (this, false);
        }
        text
    }

    pub(super) fn paragraph_here(&mut self, ability: &Ability) -> String {
        if let Some(modal) = ability.modes() {
            return self.modal_paragraph(ability, modal);
        }
        self.begin(ability.targets(), ability.trigger());
        self.ability = Some(*ability);
        if let Some(text) = self.designation_paragraph(ability) {
            return text;
        }
        if let Some(text) = self.symbol_paragraph(ability) {
            return text;
        }
        if let Some(keyword) =
            (self.protection_line(ability)).or_else(|| self.keyword_line(ability, true))
        {
            return keyword;
        }
        if let Some(companion) = self.companion(ability) {
            return companion;
        }
        if let Some(text) = self.hand_action(ability) {
            return text;
        }
        if let Some(room) = ability.room_of() {
            return self.room(room, ability);
        }
        if let Some((first, last)) = ability.chapter_numbers() {
            let chapters = (first..=last).map(roman).collect::<Vec<_>>().join(", ");
            return format!("{chapters} — {}", sentences(&self.body(ability.body())));
        }
        let clauses = match ability.kind() {
            AbilityKind::Spell => {
                if let Some(enchant) = self.enchant(ability) {
                    return enchant;
                }
                // The gift, the first instruction, is said by the keyword's line.
                let mut clauses = if let Some((_, false)) = ability.gift()
                    && let Behavior::Data(Effect::Sequence([_, rest @ ..])) = ability.body()
                {
                    self.effect(&Effect::Sequence(rest))
                } else {
                    self.body(ability.body())
                };
                if ability.refuses_copies() {
                    clauses.insert(0, "This spell can't be copied".to_owned());
                }
                if ability.least_x() > 0 {
                    clauses.push("X can't be 0".to_owned());
                }
                clauses
            }
            AbilityKind::Activated => {
                let cost = self.cost_text(ability.cost());
                // A cost that sacrifices, discards, or removes counters from the object names it.
                // "Remove a +1/+1 counter from this creature: It deals 1 damage to any
                // target."
                self.this_is_it = entry::cost_names_this(ability.cost())
                    || entry::cost_removes_one_counter(ability.cost())
                        && matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. }));
                // A cost that names the object leaves the effect to name it again.
                self.this_named.set(false);
                let body = self.body(ability.body());
                self.this_is_it = false;
                let prefix = keyword_prefix(ability);
                let mut text = format!("{prefix}{cost}: {}", sentences(&body));
                self.define_cost_x(ability, &mut text);
                // Forecast's timing is the keyword's, said in its reminder text.
                if !ability.is_forecast() {
                    self.activation_instructions(ability, &mut text);
                }
                return text;
            }
            AbilityKind::Mana => {
                let cost = self.cost_text(ability.cost());
                let prefix = limit_keyword(ability.limit());
                let mut said = sentences(&self.body(ability.body()));
                if ability.is_for_chosen_player() {
                    said = said::for_chosen_player(&said);
                }
                let mut text = format!("{prefix}{cost}: {said}");
                self.mana_activation_instructions(ability, &mut text);
                self.limit_reminder(ability, &mut text);
                return text;
            }
            AbilityKind::Triggered => self.triggered(ability),
            AbilityKind::Static => self.static_clauses(ability),
            AbilityKind::Replacement => self.replacement(ability),
            AbilityKind::ManaChange => self.mana_change_ability(ability),
        };
        super::keyword_effects::cipher_apart(sentences(&clauses))
    }
}

/// The sentences that say how often a triggered ability triggers or acts.
fn say_trigger_limits(ability: &Ability, clauses: &mut Vec<String>) {
    if ability.is_once_each_turn() {
        clauses.push("This ability triggers only once each turn".to_owned());
    }
    if ability.limit() == crate::Limit::Once {
        clauses.push("This ability triggers only once".to_owned());
    }
    if ability.limit() == crate::Limit::TwiceEachTurn {
        clauses.push("This ability triggers only twice each turn".to_owned());
    }
    if ability.limit() == crate::Limit::DoOnceEachTurn {
        clauses.push("Do this only once each turn".to_owned());
    }
}

/// "Draw a card if your life total is greater than your starting life total.": the "if" of a
/// trigger's whole effect, asked only as it resolves, follows the instruction. An "if" that
/// follows the trigger event is the intervening one instead
/// ([CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)): "A triggered ability may
/// read “When/Whenever/At [trigger event], if [condition], [effect].”" An "Otherwise" that does
/// the same thing as the instruction keeps the "if" first.
fn resolution_if_last(body: Behavior, clauses: &mut [String]) {
    let Behavior::Data(Effect::If {
        condition: condition @ (Condition::Compare(..) | Condition::Is(..)),
        then,
        otherwise,
    }) = body
    else {
        return;
    };
    // "If five or more mana was spent to cast that spell, ... instead" keeps its "if" first.
    if matches!(condition, Condition::Compare(Amount::ManaSpent(_), ..)) {
        return;
    }
    let other = otherwise.is_some_and(|otherwise| {
        std::mem::discriminant(*then) != std::mem::discriminant(otherwise)
    });
    if clauses.len() != 1 + usize::from(other) || otherwise.is_some() != other {
        return;
    }
    let Some(first) = clauses.first_mut() else {
        return;
    };
    let Some((condition, instruction)) = first
        .strip_prefix("if ")
        .and_then(|rest| rest.split_once(", "))
    else {
        return;
    };
    // A pronoun would come before what it names.
    let pronoun = instruction
        .split(' ')
        .any(|word| matches!(word, "it" | "its" | "them" | "instead"));
    if !pronoun && !instruction.contains(',') {
        *first = format!("{instruction} if {condition}");
    }
}

/// The intervening "if" of an ability that asks whether its card is still in its owner's
/// graveyard.
pub(in crate::render) const BURIED: Condition = exists(&this_card_in_graveyard());

/// Whether an intervening "if" about this object leaves "it" for the instruction after: "At the
/// beginning of your draw step, if this artifact is tapped, it deals 1 damage to you", "if Katara
/// is tapped, put a +1/+1 counter on her", "if Hydro-Man is a creature, he gets +1/+1 until end
/// of turn."
const fn condition_names_this(ability: &Ability) -> bool {
    matches!(ability.condition(), Some(Condition::Is(Objects::This, _)))
        && matches!(
            ability.body(),
            Behavior::Data(
                Effect::DealDamage { .. }
                    | Effect::AddCounters {
                        objects: Objects::This,
                        ..
                    }
                    | Effect::Modify {
                        objects: Objects::This,
                        ..
                    }
            )
        )
}

impl Ctx {
    /// What a spell or an ability does: its effect's clauses, or a marked placeholder for a
    /// Rust body, which has no text to render.
    pub(super) fn body(&mut self, body: Behavior) -> Vec<String> {
        match body {
            Behavior::Data(effect) => self.effect_after_choosing(effect),
            Behavior::Custom(_) => vec!["[custom ability]".to_owned()],
        }
    }

    fn trigger_lead(&mut self, trigger: &crate::Trigger, ability: &Ability) -> String {
        let mut lead = self.trigger_text(trigger);
        if entry::enters_or_attacks(trigger) {
            lead = format!("whenever {} enters or attacks", self.this);
        } else if let Some(both) = self
            .either_of_two_verbs(trigger)
            .or_else(|| self.transforms_or_enters_transformed(trigger))
            .or_else(|| self.enters_or_becomes_target(trigger))
            .or_else(|| self.you_or_a_permanent_becomes_target(trigger))
        {
            lead = both;
        } else {
            let several = trigger.events().nth(2).is_some();
            for other in trigger.events().skip(1) {
                let said = self.trigger_text(other);
                if super::acts::join_next(trigger, &mut lead, &said) {
                    continue;
                }
                // "Whenever you cast an instant or sorcery spell or activate an ability".
                if super::acts::casts_or_activates(trigger)
                    && let Some(rest) = said.strip_prefix("whenever you ")
                {
                    lead.push_str(" or ");
                    lead.push_str(rest);
                    continue;
                }
                // "Whenever a creature dies or a creature card is put into a graveyard from a
                // library": two ways into a graveyard share one "whenever".
                match said.strip_prefix("whenever ") {
                    Some(rest)
                        if trigger.event == TriggerEvent::Dies
                            && matches!(
                                other.event,
                                TriggerEvent::PutIntoGraveyard { .. }
                                    | TriggerEvent::PutIntoGraveyardFrom(_)
                                    | TriggerEvent::LeavesGraveyard
                            )
                            && lead.starts_with("whenever ") =>
                    {
                        lead.push_str(if several { ", or " } else { " or " });
                        lead.push_str(rest);
                    }
                    _ => {
                        lead.push_str(" and ");
                        lead.push_str(&said);
                    }
                }
            }
        }
        // "At the beginning of each player's upkeep, this artifact deals 1 damage to that
        // player": Oracle text says whose step it is when the effect refers to that player.
        if super::triggers::names_the_steps_player(ability) {
            lead = lead.replacen("each ", "each player's ", 1);
        }
        // "At the beginning of the end step, sacrifice this creature": an ability that takes
        // its own object away happens once, and Oracle text says "the" end step.
        if super::turn_points::takes_itself_away_once(ability) {
            lead = lead.replacen("of each end step", "of the end step", 1);
        }
        if ability.limit() == crate::Limit::FirstTimeEachTurn {
            lead.push_str(" for the first time each turn");
        }
        // "When you cast a spell, return this creature": the ability removes its source, so
        // it happens once.
        // "When enchanted creature leaves the battlefield": its Aura leaves with it.
        let loses_host = matches!(
            (trigger.event, trigger.subject),
            (TriggerEvent::Leaves, Subject::AttachedTo)
        );
        // "Whenever a player cycles a card, return this creature" keeps "whenever".
        let cycles = matches!(trigger.event, TriggerEvent::Cycles);
        // "When enchanted creature is dealt damage, destroy it": it happens once.
        if (removes_its_source(ability.body()) && !cycles
            || (self.in_graveyard
                && trigger.event == TriggerEvent::Casts
                && matches!(
                    ability.body(),
                    Behavior::Data(Effect::Sequence([Effect::Exile(Objects::This), ..]))
                ))
            || loses_host
            || super::triggers::destroys_damaged_host(trigger, &ability.body()))
            && let Some(rest) = lead.strip_prefix("whenever ")
        {
            lead = format!("when {rest}");
        }
        // "At the beginning of your upkeep, if this card is in your graveyard, you may pay
        // {2}{G}. If you do, return it to your hand": the condition has said where the card
        // is, so the return doesn't say it again. The words come only from the condition, so
        // a definition that never re-checks it (CR 603.4) doesn't render them.
        self.said_buried = ability.condition() == Some(&BURIED)
            && self.in_graveyard
            && !returns_itself(ability.body());
        self.trigger_condition(lead, ability)
    }

    /// A triggered ability's clauses ([CR 603.1](https://yawgatog.com/resources/magic-rules/#R6031)):
    /// "Triggered abilities have a trigger condition and an effect. They are written as
    /// '[When/Whenever/At] [trigger condition or event], [effect]. [Instructions (if
    /// any).]'"
    pub(super) fn triggered(&mut self, ability: &Ability) -> Vec<String> {
        let Some(trigger) = ability.trigger() else {
            return self.body(ability.body());
        };
        let lead = self.trigger_lead(trigger, ability);
        self.this_is_it = lead_names_this(trigger, ability);
        self.it_next
            .set(Self::lead_names_the_actor(trigger, ability));
        let mut clauses = self.body(ability.body());
        self.this_is_it = false;
        self.it_next.set(false);
        if ability.condition().is_none() {
            resolution_if_last(ability.body(), &mut clauses);
        }
        match clauses.first_mut() {
            Some(first)
                if matches!(trigger.subject, Subject::Carried(_))
                    && matches!(ability.body(), Behavior::Data(Effect::Earthbend { .. })) =>
            {
                *first = format!("{lead}, you {}", super::words::uncapitalized(first));
            }
            Some(first) => *first = format!("{lead}, {}", super::words::uncapitalized(first)),
            None => clauses.push(lead),
        }
        say_trigger_limits(ability, &mut clauses);
        // The trigger has said where the card is, so what moves it need not.
        if self.said_buried {
            for clause in &mut clauses {
                *clause = clause.replace(" from your graveyard on top of ", " on top of ");
            }
        }
        clauses
    }

    /// The whole of an ability that a keyword names, as its keyword: "Crew 5", "Cycling
    /// {3}", "Dredge 3" ([CR 702.122a](https://yawgatog.com/resources/magic-rules/#R702122a),
    /// [CR 702.29a](https://yawgatog.com/resources/magic-rules/#R70229a),
    /// [CR 702.52a](https://yawgatog.com/resources/magic-rules/#R70252a)).
    /// Protection a permanent's own static ability gives it, as its keyword (CR 702.16a):
    /// "Protection is a static ability, written “Protection from [quality].”"
    fn protection_line(&mut self, ability: &Ability) -> Option<String> {
        let Some(LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications,
        }) = ability.layer()
        else {
            return None;
        };
        if ability.kind() != AbilityKind::Static || modifications.is_empty() {
            return None;
        }
        // Each is "protection from [quality]", and the word is said once.
        let mut from = Vec::with_capacity(modifications.len());
        for modification in *modifications {
            let Modification::AddProtection(quality) = modification else {
                return None;
            };
            // "This creature has protection from the chosen color" is a sentence.
            if quality.is_read_from_the_game() {
                return None;
            }
            let said = self.protection(*quality, super::protection::SaidBy::Static);
            from.push(said.strip_prefix("protection ").unwrap_or(&said).to_owned());
        }
        Some(format!("Protection {}", list(&from, "and")))
    }

    /// "[Its] power is equal to [amount]", "[its] toughness is equal to [amount]", or both, of
    /// a characteristic-defining [`Modification::DefinePt`].
    fn definition(
        &mut self,
        who: &str,
        power: Option<&'static Amount>,
        toughness: Option<&'static Amount>,
    ) -> String {
        let whose = possessive(who);
        match (power, toughness) {
            (Some(power), None) => format!("{whose} power is equal to {}", self.amount(*power)),
            (None, Some(toughness)) => {
                format!("{whose} toughness is equal to {}", self.amount(*toughness))
            }
            (Some(power), Some(toughness)) if power == toughness => format!(
                "{whose} power and toughness are each equal to {}",
                self.amount(*power)
            ),
            (Some(power), Some(toughness)) => {
                // "Its toughness is equal to that number plus 1": a toughness said from the
                // power names it as "that number".
                let toughness = if let Amount::Plus(n, of) = *toughness
                    && of == power
                {
                    format!("that number plus {n}")
                } else {
                    self.amount(*toughness)
                };
                format!(
                    "{whose} power is equal to {} and its toughness is equal to {toughness}",
                    self.amount(*power)
                )
            }
            (None, None) => {
                unreachable!("the definition check refuses a definition of neither number")
            }
        }
    }

    /// One part of a static ability's continuous effect, said of `who`.
    #[allow(clippy::too_many_lines, reason = "one arm per modification")]
    pub(super) fn layered_part(
        &mut self,
        modification: Modification,
        who: &str,
        plural: bool,
    ) -> Part {
        let verb =
            |single: &'static str, several: &'static str| if plural { several } else { single };
        let (has, is) = (verb("has", "have"), verb("is", "are"));
        let its = verb("its", "their");
        Part::Predicate(match modification {
            Modification::Control => return Part::Clause(format!("you control {who}")),
            Modification::DefinePt { power, toughness } => {
                return Part::Clause(self.definition(who, power, toughness));
            }
            Modification::AddTypes(set) => {
                let types = if plural {
                    plural_types(set)
                } else {
                    a_types(set)
                };
                format!("{is} {types} in addition to {its} other types")
            }
            Modification::RemoveTypes(set) => format!("{is}n't {}", a_types(set)),
            Modification::RemoveSubtype(set) => format!("{is}n't {}", with_article(set.name())),
            Modification::AddSupertypes(set) => {
                format!("{is} {}", super::words::supertypes(set).join(" "))
            }
            Modification::RemoveSupertypes(set) => {
                format!("{is}n't {}", super::words::supertypes(set).join(" "))
            }
            Modification::SetTypes(set) => {
                format!("{is} {} and loses all other card types", a_types(set))
            }
            Modification::AddSubtypeWord(word) => {
                let subtype = word.read(&self.words);
                let name = if plural {
                    super::words::plural(subtype.name())
                } else {
                    with_article(subtype.name())
                };
                format!(
                    "{is} {name} in addition to {its} other {}",
                    other_types(subtype)
                )
            }
            Modification::SetSubtypeWord(word) => {
                format!("{is} {}", with_article(word.read(&self.words).name()))
            }
            Modification::SetLandTypeWords(set) => {
                format!("{is} {}", land_types(set.read(&self.words), plural))
            }
            Modification::AddKeywords(Keywords::UNTARGETABLE_BY_NONGREEN) => {
                "can't be the target of nongreen spells your opponents control or abilities from \
                 nongreen sources your opponents control"
                    .to_owned()
            }
            Modification::HexproofFromChosenColor | Modification::HexproofFromOwnColors => {
                format!("{has} {}", super::modify::hexproof_from_color(modification))
            }
            Modification::AddKeywords(set) => format!("{has} {}", list(&keywords(set), "and")),
            Modification::AddProtection(from) => {
                format!(
                    "{has} {}",
                    self.protection(from, super::protection::SaidBy::Static)
                )
            }
            Modification::GrantToCards(ix) if self.gives_foretell(ix) => format!(
                "{has} foretell. Its foretell cost is equal to its mana cost reduced by {{2}}"
            ),
            Modification::Grant(ix) | Modification::GrantToCards(ix) => {
                format!("{has} {}", self.given_to_cards(ix))
            }
            Modification::GrantEscape => format!(
                "{has} escape. The escape cost is equal to the card's mana cost plus {}",
                list(&self.cost_actions(Cost::of_parts(&ESCAPE_EXILES)), "and")
            ),
            // "Nonland permanent cards in your graveyard have retrace", as Six says.
            Modification::GrantRetrace => format!("{has} retrace"),
            // "... has jump-start", as Niv-Mizzet, Supreme says.
            Modification::GrantJumpStart => format!("{has} jump-start"),
            Modification::GrantBeamMeUp { exclude_source } => self.beam_me_up(has, exclude_source),
            Modification::BorrowKeywords { keywords, from } => {
                format!("{has} {}", self.borrowed_keywords(keywords, from))
            }
            Modification::BorrowProtection(from) => {
                format!("{has} {}", self.borrowed_protection(from))
            }
            Modification::GrantMayhem => format!("{has} {GRANTED_MAYHEM}"),
            // "Land cards in your graveyard have dredge 2", as The Necrobloom says.
            Modification::GrantDredge(n) => format!("{has} dredge {n}"),
            Modification::GrantMiracle(cost) => format!("{has} miracle {}", mana_text(cost)),
            Modification::GrantOthers => format!("{has} this card's other abilities"),
            Modification::GrantFlashback { cost } => {
                format!("{has} {}", super::lent::flashback(cost))
            }
            Modification::ReadColorWordsAsChosen => return super::chosen::color_words(),
            Modification::SetName(name) => format!("{is} named {name}"),
            Modification::CopyEntryChoice => format!("{is} a copy of {}", self.chosen_permanent()),
            Modification::ControlBy(player) => {
                return Part::Clause(
                    self.clause(*player, ("control", "controls"), |_| who.to_owned()),
                );
            }
            Modification::SetBasePower(power) => format!("{has} {}", self.base_power(*power)),
            Modification::SetBaseToughness(toughness) => {
                format!("{has} {}", self.base_toughness(*toughness))
            }
            Modification::Lend(lent) => format!("{has} {}", self.lent(lent)),
            // "Creatures you control are every creature type", as Maskwood Nexus says.
            Modification::AddEveryCreatureType => format!("{is} every creature type"),
            // "Lands you control are every basic land type in addition to their other types."
            Modification::AddEveryBasicLandType => {
                format!("{is} every basic land type in addition to {its} other types")
            }
            Modification::CopyCreatureTypesFrom(&of) => self.taken_creature_types(has, of),
            Modification::ModifyPt(power, toughness) => {
                format!("{} {}", verb("gets", "get"), pt_change(power, toughness))
            }
            Modification::ModifyPtLarge(power, toughness) => {
                format!("{} {}", verb("gets", "get"), pt_change(power, toughness))
            }
            Modification::MultiplyPt { .. } | Modification::ColorOfManaProduced => {
                unreachable!("only a resolving effect says it")
            }
            Modification::ModifyPtBy {
                power,
                toughness,
                signs,
            } => {
                let change = self.pt_by(*power, *toughness, signs);
                format!("{} {change}", verb("gets", "get"))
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
            // "... and can't have or gain first strike", as Archetype of Courage says.
            Modification::CantHaveKeywords(set) => {
                format!("can't have or gain {}", list(&keywords(set), "and"))
            }
            Modification::SetColorWords(set) => {
                format!("{is} {}", super::words::color_words(set.read(&self.words)))
            }
            Modification::AddColorWords(set) => format!(
                "{is} {} in addition to {its} other colors",
                list(&colors(set.read(&self.words)), "and")
            ),
            Modification::Chosen { kind, set } => {
                super::chosen::modification(is, plural, kind, set)
            }
            Modification::SetBasePt(power, toughness) => {
                format!("{has} {}", self.base_pt(*power, *toughness))
            }
            Modification::SwitchPt => {
                format!("{has} {its} power and toughness switched")
            }
        })
    }

    /// The ability at `ix` of the face being rendered, in quotation marks, as "loses" names
    /// it.
    pub(super) fn own_ability(&mut self, ix: crate::AbilityIx) -> String {
        match self.face.and_then(|face| face.abilities.get(ix.index())) {
            Some(ability) => match self.keyword_line(ability, false) {
                Some(keyword) => super::words::uncapitalized(&keyword),
                None => match self.enchant(ability) {
                    Some(enchant) => format!("\"{}\"", super::words::uncapitalized(&enchant)),
                    None => "that ability".to_owned(),
                },
            },
            None => "[an ability]".to_owned(),
        }
    }
}

/// Clauses as sentences: each capitalized and closed, joined by spaces.
pub(super) fn sentences(clauses: &[String]) -> String {
    clauses
        .iter()
        .map(|clause| sentence(clause))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// One part of a static ability's continuous effect as words: a whole clause, or what is
/// said of the permanents it affects, which several parts share one subject for.
pub(super) enum Part {
    Clause(String),
    Predicate(String),
}

/// Whether an ability is part of a keyword that a casting option names, whose line says
/// it: the impending ability's "isn't a creature" and its countdown, offspring's copy, and
/// evoke's sacrifice, modular's dies trigger, which its replacement's line says, and
/// reconfigure's second ability, which its first's line says, and squad's entering trigger,
/// which its casting option's line says
/// ([CR 702.176a](https://yawgatog.com/resources/magic-rules/#R702176a),
/// [CR 702.175a](https://yawgatog.com/resources/magic-rules/#R702175a),
/// [CR 702.74a](https://yawgatog.com/resources/magic-rules/#R70274a)).
pub(super) fn part_of_keyword(ability: &Ability) -> bool {
    let keyword = |condition: &Condition| {
        condition.any(&|c| {
            matches!(
                c,
                Condition::Paid(
                    CastingKind::Impending
                        | CastingKind::Offspring
                        | CastingKind::Evoke
                        | CastingKind::Dash
                        | CastingKind::Blitz
                )
            )
        })
    };
    ability.is_replicate()
        || ability.is_squad()
        || ability.gift().is_some_and(|(_, permanent)| permanent)
        || ability.is_modular_dies()
        || ability.is_reconfigure_unattach()
        || ability.self_cast_using().is_some()
        || ability.condition().is_some_and(keyword)
        || ability
            .layer()
            .and_then(|layer| layer.condition.as_ref())
            .is_some_and(keyword)
}

/// Whether the words before a triggered ability's instructions have named the object it is on, so
/// that the instructions call it "it".
fn lead_names_this(trigger: &crate::Trigger, ability: &Ability) -> bool {
    // A state trigger about the object names it, so its instructions say "it": "When
    // Dark Depths has no ice counters on it, sacrifice it." An intervening paid-cost
    // condition on this object also refers to it as "it" when the body immediately deals
    // damage: "When this creature enters, if it was kicked with its {R} kicker, it deals 2
    // damage to any target."
    matches!(
            trigger.event,
            TriggerEvent::State(&Condition::Compare(Amount::Counters(Objects::This, _), ..))
        ) || (matches!(trigger.subject, Subject::This)
            && matches!(ability.condition(), Some(Condition::Paid(_)))
            && matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. })))
            // "Whenever this creature attacks while you don't control another Dinosaur, put a
            // stun counter on it."
            || (matches!(trigger.subject, Subject::This)
                && matches!(
                    ability.condition(),
                    Some(Condition::Compare(
                        Amount::Count(Objects::Other(_)),
                        Comparison::Equal,
                        Amount::Fixed(0)
                    ))
                )
                && matches!(
                    ability.body(),
                    Behavior::Data(Effect::AddCounters {
                        objects: Objects::This,
                        ..
                    })
                ))
            // "Whenever this creature is dealt damage, it deals that much damage to any target."
            || (matches!(trigger.subject, Subject::This)
                && matches!(
                    trigger.event,
                    TriggerEvent::IsDealtDamage { .. } | TriggerEvent::IsDealtDamageAtLeast(_)
                ))
            // A trigger for damage this creature deals has already named the creature.
            || (matches!(trigger.subject, Subject::This)
                && matches!(trigger.event, TriggerEvent::DealsDamage { .. })
                && matches!(
                    ability.body(),
                    Behavior::Data(Effect::RemoveCounters {
                        objects: Objects::This,
                        ..
                    })
                ))
            // "Whenever this creature becomes the target of a spell or ability you control for
            // the first time each turn, put a +1/+1 counter on it." Damage the object deals
            // names it again: "Whenever Bonecrusher Giant becomes the target of a spell,
            // Bonecrusher Giant deals 2 damage to that spell's controller."
            || (matches!(trigger.subject, Subject::This)
                && !matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. }))
                && matches!(
                    trigger.event,
                    TriggerEvent::BecomesTarget
                        | TriggerEvent::BecomesTargetOfSpell
                        | TriggerEvent::BecomesTargetOfSpellOf(_)
                        | TriggerEvent::BecomesTargetOfSpellOrAbility
                        | TriggerEvent::BecomesTargetOfBackupAbility
                        | TriggerEvent::BecomesTargetOfAbilityOf(_)
                ))
            // "Whenever this creature blocks, it gets +1/+1 until end of turn."
            || (matches!(trigger.subject, Subject::This)
                && matches!(trigger.event, TriggerEvent::Blocks { what: None }))
            // "When this creature enters, if tribute wasn't paid, it gains haste until end of
            // turn."
            || (matches!(trigger.subject, Subject::This)
                && matches!(ability.condition(), Some(Condition::TributeNotPaid))
                && matches!(
                    ability.body(),
                    Behavior::Data(Effect::Modify {
                        objects: Objects::This,
                        ..
                    })
                ))
            // "Whenever this creature attacks, you may pay 2 life. If you do, it gains flying
            // until end of turn."
            || (matches!(trigger.subject, Subject::This)
                && matches!(trigger.event, TriggerEvent::Attacks)
                && matches!(
                    ability.body(),
                    Behavior::Data(Effect::Sequence([Effect::MayPay { .. }, Effect::If { .. }]))
                ))
            // "Whenever this creature attacks, it deals damage to defending player equal to ..."
            || (matches!(trigger.subject, Subject::This)
                && matches!(trigger.event, TriggerEvent::Attacks)
                && matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. })))
            || condition_names_this(ability)
            // "When this Spacecraft enters, it deals damage equal to ...", and "When this
            // creature dies, it deals damage equal to its power ...", where no intervening "if"
            // has called it "it" already.
            || (matches!(trigger.subject, Subject::This)
                && matches!(trigger.event, TriggerEvent::Enters | TriggerEvent::Dies)
                && ability.condition().is_none()
                && matches!(
                    ability.body(),
                    Behavior::Data(
                        Effect::DealDamage { .. }
                            | Effect::Sequence([Effect::DealDamage { .. }, ..])
                    )
                ))
            || matches!(ability.body(), Behavior::Data(effect) if super::triggers::names_itself_again(trigger, ability, effect))
            // "When this creature enters, it connives."
            || (matches!(trigger.subject, Subject::This) && super::keyword_effects::names_itself(&ability.body()))
            // A self enters trigger has already named the permanent receiving X counters.
            || (matches!(trigger.subject, Subject::This)
                && trigger.event == TriggerEvent::Enters
                && matches!(
                    ability.body(),
                    Behavior::Data(Effect::Sequence([
                        Effect::AddCounters {
                            objects: Objects::This,
                            count: Amount::X,
                            ..
                        },
                        ..
                    ]))
                ))
}

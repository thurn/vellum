//! The templates of an ability's parts: its cost ([`Cost`]), its trigger ([`Trigger`]),
//! what a static ability does to objects ([`LayerSpec`]), a replacement ([`Replacement`]),
//! and the whole ability as one paragraph. A rule change's template is in `rules.rs`.

use super::Ctx;
use super::designations::roman;
use super::filters::Kind;
use super::words::{
    a_types, capitalized, colors, keywords, land_types, list, mana_text, other_types, plural_types,
    possessive, protection, pt_change, sentence, supertypes, types, with_article,
};
use crate::ability::{Ability, AbilityKind, Behavior, Timing};
use crate::continuous::{LayerSpec, Modification, Replacement, Rewrite};
use crate::cost::{CastingKind, Cost, CostPart, ESCAPE_EXILES, Measure};
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::index::GrantIx;
use crate::trigger::{Subject, TriggerEvent};
mod backup;
mod commander;
pub(super) mod counters;
mod craft;
mod cycling;
mod dies;
mod encore;
mod entry;
mod exert;
mod firebending;
mod gift;
mod graveyard_returns;
mod growth;
mod hideaway;
pub(super) mod keywords;
mod modal;
mod permanent_costs;
mod soulbond;
pub(super) use commander::says_the_next;
pub(super) use entry::{fabricate_choice, may_add_counter_clauses};
pub(super) use firebending::firebending_label;
pub(super) use permanent_costs::{blitz_line, cast_self_using, permissions_using};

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
        let mut text = self.paragraph_here(ability);
        if let Some(x) = self.x_is.take()
            && let Some(sentence) = text.strip_suffix('.')
        {
            text = format!("{sentence}, where X is {x}.");
        }
        let text = self.apply_designation(ability, text);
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
        if let Some(condition) = ability.companion_condition() {
            return format!("Companion — {}", sentence(&self.deck_condition(condition)));
        }
        if let Some(opening) = ability.opening_hand_action() {
            return self.opening_hand(opening);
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
                if let Some((_, false)) = ability.gift()
                    && let Behavior::Data(Effect::Sequence([_, rest @ ..])) = ability.body()
                {
                    self.effect(&Effect::Sequence(rest))
                } else {
                    self.body(ability.body())
                }
            }
            AbilityKind::Activated => {
                let cost = self.cost_text(ability.cost());
                // A cost that sacrifices, discards, or removes counters from the object names it.
                self.this_is_it = cost_names_this(ability.cost());
                let body = self.body(ability.body());
                self.this_is_it = false;
                let prefix = if ability.is_channel() {
                    "Channel — "
                } else {
                    limit_keyword(ability.limit())
                };
                let mut text = format!("{prefix}{cost}: {}", sentences(&body));
                self.activation_instructions(ability, &mut text);
                return text;
            }
            AbilityKind::Mana => {
                let cost = self.cost_text(ability.cost());
                let prefix = limit_keyword(ability.limit());
                let mut text = format!("{prefix}{cost}: {}", sentences(&self.body(ability.body())));
                if let Some(&filter) = ability.only_if_you_control() {
                    let noun = self
                        .noun(filter, Kind::Permanent)
                        .indefinite(Kind::Permanent);
                    text.push_str(" Activate only if you control ");
                    text.push_str(&noun);
                    text.push('.');
                }
                if let Some(&condition) = ability.condition() {
                    text.push_str(" Activate only if ");
                    text.push_str(&self.condition(condition));
                    text.push('.');
                }
                if let Some(restriction) = ability.spend() {
                    text.push(' ');
                    text.push_str(&self.spend_only(restriction));
                }
                if ability.is_once_each_turn() {
                    text.push_str(" Activate only once each turn.");
                }
                if ability.timing() == Timing::AsInstant {
                    text.push_str(" Activate only as an instant.");
                }
                self.limit_reminder(ability, &mut text);
                return text;
            }
            AbilityKind::Triggered => self.triggered(ability),
            AbilityKind::Static => self.static_clauses(ability),
            AbilityKind::Replacement => self.replacement(ability),
            AbilityKind::ManaChange => {
                let change = ability.changes_mana().expect("mana change ability");
                vec![self.mana_change_clause(change)]
            }
        };
        sentences(&clauses)
    }
}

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

/// Whether `cost` names the source object, so its effect refers to it as "it".
fn cost_names_this(cost: &crate::cost::Cost) -> bool {
    cost.parts().iter().any(|part| {
        matches!(
            part,
            CostPart::This(
                crate::cost::CostAction::Sacrifice
                    | crate::cost::CostAction::Discard
                    | crate::cost::CostAction::RemoveCounters(..)
            )
        )
    })
}

/// Whether `trigger` is this object entering or attacking, which Oracle text says as one:
/// "Whenever this creature enters or attacks".
fn enters_or_attacks(trigger: &crate::Trigger) -> bool {
    let mut events = trigger.events();
    let plain = |found: Option<&crate::Trigger>, wanted: crate::Trigger| {
        found.is_some_and(|found| {
            found.event == wanted.event
                && found.whose == wanted.whose
                && matches!(found.subject, crate::Subject::This)
        })
    };
    plain(events.next(), crate::Trigger::ENTERS)
        && plain(events.next(), crate::Trigger::ATTACKS)
        && events.next().is_none()
}

impl Ctx {
    /// What a spell or an ability does: its effect's clauses, or a marked placeholder for a
    /// Rust body, which has no text to render.
    pub(super) fn body(&mut self, body: Behavior) -> Vec<String> {
        match body {
            Behavior::Data(effect) => self.effect(effect),
            Behavior::Custom(_) => vec!["[custom ability]".to_owned()],
        }
    }

    fn trigger_lead(&mut self, trigger: &crate::Trigger, ability: &Ability) -> String {
        let mut lead = self.trigger_text(trigger);
        if enters_or_attacks(trigger) {
            lead = format!("whenever {} enters or attacks", self.this);
        } else {
            for other in trigger.events().skip(1) {
                lead.push_str(" and ");
                lead.push_str(&self.trigger_text(other));
            }
        }
        // "At the beginning of each player's upkeep, this artifact deals 1 damage to that
        // player": Oracle text says whose step it is when the effect refers to that player.
        if super::triggers::names_the_steps_player(ability) {
            lead = lead.replacen("each ", "each player's ", 1);
        }
        if ability.limit() == crate::Limit::FirstTimeEachTurn {
            lead.push_str(" for the first time each turn");
        }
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
        // A state trigger about the object names it, so its instructions say "it": "When
        // Dark Depths has no ice counters on it, sacrifice it." An intervening paid-cost
        // condition on this object also refers to it as "it" when the body immediately deals
        // damage: "When this creature enters, if it was kicked with its {R} kicker, it deals 2
        // damage to any target."
        self.this_is_it = matches!(
            trigger.event,
            TriggerEvent::State(&Condition::Compare(Amount::Counters(Objects::This, _), ..))
        ) || (matches!(trigger.subject, Subject::This)
            && matches!(ability.condition(), Some(Condition::Paid(_)))
            && matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. })))
            // "Whenever this creature is dealt damage, it deals that much damage to any target."
            || (matches!(trigger.subject, Subject::This)
                && matches!(trigger.event, TriggerEvent::IsDealtDamage { .. }))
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
                        | TriggerEvent::BecomesTargetOfSpellOrAbility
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
            || (matches!(trigger.subject, Subject::This) && super::keyword_effects::connives_itself(&ability.body()))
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
                ));
        let mut clauses = self.body(ability.body());
        self.this_is_it = false;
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
        if ability.is_once_each_turn() {
            clauses.push("This ability triggers only once each turn".to_owned());
        }
        if ability.limit() == crate::Limit::DoOnceEachTurn {
            clauses.push("Do this only once each turn".to_owned());
        }
        clauses
    }

    /// The whole of an ability that a keyword names, as its keyword: "Crew 5", "Cycling
    /// {3}", "Dredge 3" ([CR 702.122a](https://yawgatog.com/resources/magic-rules/#R702122a),
    /// [CR 702.29a](https://yawgatog.com/resources/magic-rules/#R70229a),
    /// [CR 702.52a](https://yawgatog.com/resources/magic-rules/#R70252a)).
    /// Protection a permanent's own static ability gives it, as its keyword (CR 702.16a):
    /// "Protection is a static ability, written “Protection from [quality].”"
    fn protection_line(&self, ability: &Ability) -> Option<String> {
        let Some(LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: [Modification::AddProtection(from)],
        }) = ability.layer()
        else {
            return None;
        };
        (ability.kind() == AbilityKind::Static)
            .then(|| capitalized(&protection(*from, &self.words)))
    }

    /// A companion's condition: "each permanent card in your starting deck has mana value 2
    /// or less". What every card must pass is said after "has" when it is only words after
    /// the noun ("card with mana value 2 or less"), and as "is a [noun]" otherwise.
    fn deck_condition(&mut self, condition: &crate::DeckCondition) -> String {
        let kind = Kind::Card(None);
        let each = self.noun(condition.each, kind).singular(kind);
        let has = self.noun(condition.has, kind).singular(kind);
        let has = match has.strip_prefix("card with ") {
            Some(rest) => format!("has {rest}"),
            None => format!("is {}", with_article(&has)),
        };
        format!("each {each} in your starting deck {has}")
    }

    /// The objects `layer` affects, as the subject of its sentence, and whether they are plural.
    fn layered_subject(&mut self, layer: &LayerSpec) -> (String, bool) {
        if let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = layer.affected
            && super::references::mentions_owner(filter)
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
        } else if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = layer.affected
            && layer
                .modifications
                .iter()
                .any(super::modify::counts_its_creature_types)
        {
            // "Each non-Human creature you control gets +1/+1 for each of its creature types".
            let kind = Kind::Permanent;
            (
                format!("each {}", self.noun(filter, kind).singular(kind)),
                false,
            )
        } else if let Objects::Everywhere(filter) = layer.affected
            && let Some(zone) = super::filters::zone_of(filter)
            && matches!(layer.modifications, [Modification::GrantRetrace])
        {
            // A retrace grant says its cards in the plural, as Six's "nonland permanent cards
            // in your graveyard have retrace" and Wrenn and Six's emblem's "Instant and
            // sorcery cards in your hand have retrace" do.
            let card = Kind::Card(Some(zone));
            (self.noun(filter, card).plural(card), true)
        } else if let Objects::Everywhere(filter) = layer.affected
            && let Some(zone) = super::filters::zone_of(filter)
            && matches!(layer.modifications, [Modification::GrantFlashback { .. }])
        {
            // "Each non-Lesson instant and sorcery card in your graveyard has flashback", as
            // Iroh, Grand Lotus says.
            let card = Kind::Card(Some(zone));
            let each = self.noun(filter, card).every(card, false);
            (format!("each {each}"), false)
        } else {
            (
                self.modified_objects(layer.affected),
                self.is_plural(layer.affected),
            )
        }
    }

    /// What a static ability's continuous effect does to its affected objects
    /// ([CR 611.3](https://yawgatog.com/resources/magic-rules/#R6113)).
    pub(super) fn layered(&mut self, layer: &LayerSpec) -> String {
        let (who, plural) = self.layered_subject(layer);
        if let Some(text) = self.becomes_artifact_creature(layer) {
            return text;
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
        let mut clauses = Vec::new();
        let mut predicates = Vec::<String>::new();
        let mut after_keywords = false;
        let mut said = 0;
        for (at, &modification) in layer.modifications.iter().enumerate() {
            if at < said || self.said_by_keyword_grant(modification, layer.modifications) {
                continue;
            }
            let is = if plural { "are" } else { "is" };
            if let Some((types, count)) = self.added_types(&layer.modifications[at..], is, plural) {
                predicates.push(types);
                (said, after_keywords) = (at + count, false);
                continue;
            }
            // "has haste and ward {1}": a granted ability directly after the keywords the same
            // static ability adds joins their list instead of repeating the verb.
            if let (Modification::Grant(ix), true) = (modification, after_keywords) {
                let granted = self.granted(ix);
                if let Some(last) = predicates.last_mut() {
                    last.push_str(" and ");
                    last.push_str(&granted);
                    after_keywords = false;
                    continue;
                }
            }
            let part = self.layered_part(modification, &who, plural);
            // "has deathtouch and haste": keywords added by two parts, in the order Oracle
            // prints them rather than the order of the keyword bits, share one verb.
            if after_keywords
                && matches!(modification, Modification::AddKeywords(_))
                && let Part::Predicate(predicate) = &part
                && let Some(last) = predicates.last_mut()
            {
                let verb = if plural { "have " } else { "has " };
                last.push_str(" and ");
                last.push_str(predicate.strip_prefix(verb).unwrap_or(predicate));
                continue;
            }
            after_keywords = matches!(modification, Modification::AddKeywords(_));
            match part {
                Part::Clause(clause) => clauses.push(clause),
                Part::Predicate(predicate) => predicates.push(predicate),
            }
        }
        if !predicates.is_empty() {
            clauses.push(format!("{who} {}", list(&predicates, "and")));
        }
        list(&clauses, "and")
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
    fn layered_part(&mut self, modification: Modification, who: &str, plural: bool) -> Part {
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
            Modification::AddSupertypes(set) => {
                format!("{is} {}", super::words::supertypes(set).join(" "))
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
            Modification::AddKeywords(set) => format!("{has} {}", list(&keywords(set), "and")),
            Modification::AddProtection(from) => {
                format!("{has} {}", protection(from, &self.words))
            }
            Modification::Grant(ix) => format!("{has} {}", self.granted(ix)),
            Modification::GrantEscape => format!(
                "{has} escape. The escape cost is equal to the card's mana cost plus {}",
                list(&self.cost_actions(Cost::of_parts(&ESCAPE_EXILES)), "and")
            ),
            // "Nonland permanent cards in your graveyard have retrace", as Six says.
            Modification::GrantRetrace => format!("{has} retrace"),
            Modification::GrantMayhem => format!("{has} {GRANTED_MAYHEM}"),
            Modification::GrantOthers => format!("{has} this card's other abilities"),
            Modification::GrantFlashback { cost } => {
                format!("{has} {}", super::lent::flashback(cost))
            }
            Modification::SetName(name) => format!("{is} named {name}"),
            Modification::ControlBy(player) => {
                return Part::Clause(
                    self.clause(*player, ("control", "controls"), |_| who.to_owned()),
                );
            }
            Modification::SetBasePower(power) => format!("{has} {}", self.base_power(*power)),
            Modification::Lend(lent) => format!("{has} {}", self.lent(lent)),
            // "Creatures you control are every creature type", as Maskwood Nexus says.
            Modification::AddEveryCreatureType => format!("{is} every creature type"),
            // "Lands you control are every basic land type in addition to their other types."
            Modification::AddEveryBasicLandType => {
                let whose = if plural { "their" } else { "its" };
                format!("{is} every basic land type in addition to {whose} other types")
            }
            Modification::ModifyPt(power, toughness) => {
                format!("{} {}", verb("gets", "get"), pt_change(power, toughness))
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
            Modification::LoseAbility(ix) => {
                format!("{} {}", verb("loses", "lose"), self.own_ability(ix))
            }
            Modification::LoseKeywords(set) => {
                format!("{} {}", verb("loses", "lose"), list(&keywords(set), "and"))
            }
            // "Creatures your opponents control lose first strike and can't have or gain first
            // strike", as Archetype of Courage says.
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

    /// An ability a continuous effect grants: a keyword as its keyword ("crew 5"), any
    /// other in quotation marks.
    pub(super) fn granted(&mut self, ix: GrantIx) -> String {
        let Some(ability) = self.face.and_then(|face| face.grants.get(ix.index())) else {
            return "[granted ability]".to_owned();
        };
        self.quoted(ability)
    }

    /// An ability another object has, as a granted ability or a token's ability is written: a
    /// keyword as it is, anything else in quotation marks.
    pub(super) fn quoted(&mut self, ability: &Ability) -> String {
        if let Some(text) = self.designation_paragraph(ability) {
            return text;
        }
        if let Some(keyword) = self.keyword_line(ability, false) {
            // A keyword whose cost follows a dash is a sentence of its own, quoted as
            // written: have "Ward—Pay 2 life."
            if keyword.ends_with('.') && keyword.contains('\u{2014}') {
                return format!("\"{keyword}\"");
            }
            return super::words::uncapitalized(&keyword);
        }
        let saved = (
            self.targets,
            std::mem::take(&mut self.mentioned),
            self.trigger,
            self.ability,
        );
        let text = self.paragraph(ability);
        (self.targets, self.mentioned, self.trigger, self.ability) = saved;
        format!("\"{text}\"")
    }
}

/// Clauses as sentences: each capitalized and closed, joined by spaces.
/// The keyword an activation limit is written with before the cost, as "Boast — {1}: ...".
fn limit_keyword(limit: crate::Limit) -> &'static str {
    match limit {
        crate::Limit::Boast => "Boast — ",
        crate::Limit::Exhaust => "Exhaust — ",
        crate::Limit::PowerUp => "Power-up — ",
        crate::Limit::None
        | crate::Limit::OnceEachTurn
        | crate::Limit::FirstTimeEachTurn
        | crate::Limit::DoOnceEachTurn => "",
    }
}

pub(super) fn sentences(clauses: &[String]) -> String {
    clauses
        .iter()
        .map(|clause| sentence(clause))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Card types with their article: "an artifact creature".
/// One part of a static ability's continuous effect as words: a whole clause, or what is
/// said of the permanents it affects, which several parts share one subject for.
enum Part {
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

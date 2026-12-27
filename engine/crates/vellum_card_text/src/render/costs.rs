//! The template of a cost ([`Cost`]) as it is written before an activated ability's colon
//! or after "as an additional cost to cast this spell".

mod blight;
mod counted_mana;
mod counters;
mod exiles;
mod prompts;
mod total_power;

use blight::blight_chosen;
pub(super) use blight::blight_reminder;
pub(super) use counters::paid;
pub use counters::{counter_payment, own_counters_paid};
use counters::{removed_words, removes_one_or_more, x_counter_payment};
use exiles::evidence_words;
pub(super) use exiles::processed;
pub use prompts::{
    render_cost_cards, render_cost_permanents, render_cost_spells, render_materials,
};

use super::Ctx;
use super::filters::{Kind, Noun, zone_name};
use super::words::{capitalized, counted, list, mana_text, number, with_article};
use crate::Filter;
use crate::ability::{Ability, Limit, Timing};
use crate::cost::{Chosen, Cost, CostAction, CostPart, Measure};
use crate::effect::{Amount, Comparison, Condition, Players};
use crate::ids::Zone;
use crate::{AbilityKind, CounterKind, Objects, Words};

impl Ctx {
    /// "Eight cards from your graveyard", as the object of "exile".
    pub(super) fn exiled_cards(&mut self, chosen: Chosen) -> String {
        let kind = Kind::Card(Some(chosen.zone));
        let noun = self.noun(chosen.filter, kind);
        let cards = if let Measure::Count(n @ 2..) = chosen.measure {
            format!("{} {}", super::words::number(n), noun.plural(kind))
        } else {
            noun.indefinite(kind)
        };
        let zone = zone_name(chosen.zone);
        format!("{cards} from your {zone}")
    }

    /// Timing, limits and cost changes printed after an activated ability's effect.
    pub(super) fn activation_instructions(&mut self, ability: &Ability, text: &mut String) {
        use std::fmt::Write as _;
        if let Some(color) = ability.cost().spend_only_on_x() {
            text.push(' ');
            text.push_str(&super::words::x_spending_restriction(color));
        }
        let refuses_zero = ability.least_x() > 0 && !removes_one_or_more(ability);
        text.push_str(match (ability.refuses_copies(), refuses_zero) {
            (true, true) => " This ability can't be copied and X can't be 0.",
            (true, false) => " This ability can't be copied.",
            (false, true) => " X can't be 0.",
            (false, false) => "",
        });
        if ability.cost().measure() == Some(Measure::ForMana) {
            text.push_str(
                " For each mana in this ability's activation cost, you may tap an untapped \
                 creature you control rather than pay that mana.",
            );
        }
        // "This ability costs {X} less to activate, ... Activate only as a sorcery.": a cost
        // reduction is said before the timing. One on a condition is said before the limit too:
        // "This ability costs {4}{B} less to activate if .... Activate only once each turn."
        let reduced_first = (ability.cost_reduction().is_some()
            && ability.timing() == Timing::Sorcery)
            || ability.mana_reduction().is_some();
        if reduced_first {
            self.reduction_sentence(ability, text);
        }
        let when = match ability.condition() {
            Some(Condition::TurnOf(Players::You)) => Some("during your turn".to_owned()),
            Some(&condition) => self.turn_point(condition),
            None => None,
        };
        // "Activate only if you control ten or more permanents and only as a sorcery."
        let as_a_sorcery = ability.timing() == Timing::Sorcery;
        // "Activate only as a sorcery and only once each turn."
        let once_too =
            as_a_sorcery && ability.condition().is_none() && ability.limit() == Limit::OnceEachTurn;
        let one_sentence = as_a_sorcery
            && ability.condition().is_some()
            && when.is_none()
            && ability.limit() == Limit::None;
        text.push_str(super::paid::who_may_activate(ability));
        match ability.timing() {
            _ if ability.is_for_opponents() => {}
            Timing::Sorcery if one_sentence => {}
            Timing::Sorcery if once_too => {
                text.push_str(" Activate only as a sorcery and only once each turn.");
            }
            Timing::Sorcery => text.push_str(" Activate only as a sorcery."),
            Timing::YourTurn => text.push_str(" Activate only during your turn."),
            Timing::YourUpkeep => text.push_str(" Activate only during your upkeep."),
            // Suspend's special action says its timing in the keyword's own words.
            Timing::Instant | Timing::AsInstant | Timing::AsCastable => {}
        }
        match (ability.condition(), ability.limit()) {
            // "Activate only during your upkeep and only once each turn."
            (Some(_), limit) if let Some(when) = when => {
                let once = super::paid::and_only_once(limit);
                let _ = write!(text, " Activate only {when}{once}.");
            }
            (Some(&condition), Limit::OnceEachTurn) => {
                let condition = self.condition(condition);
                let _ = write!(
                    text,
                    " Activate only if {condition} and only once each turn."
                );
            }
            (Some(&condition), Limit::Once) => {
                let condition = self.condition(condition);
                let _ = write!(text, " Activate only if {condition} and only once.");
            }
            (Some(&condition), _) => {
                let condition = self.condition(condition);
                let sorcery = if one_sentence {
                    " and only as a sorcery"
                } else {
                    ""
                };
                let _ = write!(text, " Activate only if {condition}{sorcery}.");
            }
            (None, Limit::OnceEachTurn) if !once_too => {
                text.push_str(" Activate only once each turn.");
            }
            (None, Limit::Once) => text.push_str(" Activate only once."),
            (None, _) => {}
        }
        text.push_str(super::paid::no_more_than(ability.limit()));
        if !reduced_first {
            self.reduction_sentence(ability, text);
        }
        self.limit_reminder(ability, text);
    }

    /// "This ability costs {X} less to activate, where ...", of an ability that has a cost
    /// reduction.
    pub(super) fn reduction_sentence(&mut self, ability: &Ability, text: &mut String) {
        use std::fmt::Write as _;
        if let Some(Amount::ColorsOf(Objects::Target(spec))) = ability.aimed_cost_reduction()
            && let Some(target) = ability.targets().get(spec.index())
        {
            // "The creature it targets": whose it is goes without saying.
            let phrase = self.target_phrase(*target);
            let noun = phrase.strip_prefix("target ").unwrap_or(&phrase);
            let noun = noun.strip_suffix(" you control").unwrap_or(noun);
            let _ = write!(
                text,
                " This ability costs {{1}} less to activate for each color of the {noun} it targets."
            );
            return;
        }
        if let Some(amount) = ability.cost_reduction() {
            let reduction = self.less_by(*amount, "activate");
            let _ = write!(text, " This ability costs {reduction}.");
        }
        if let Some(reduction) = ability.mana_reduction() {
            let condition = self.condition(reduction.condition);
            let _ = write!(
                text,
                " This ability costs {} less to activate if {condition}.",
                super::words::mana_text(reduction.mana)
            );
        }
    }

    /// When a mana ability may be activated and what its mana may be spent on, printed after its
    /// product.
    pub(super) fn mana_activation_instructions(&mut self, ability: &Ability, text: &mut String) {
        use std::fmt::Write as _;
        if let Some(&filter) = ability.only_if_you_control() {
            let noun = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            let _ = write!(text, " Activate only if you control {noun}.");
        }
        // "Spend this mana only to activate an ability of a creature. Activate only if this creature
        // has another activated ability."
        if let Some(restriction) = ability.spend() {
            let sentence = self.spend_only(restriction, text);
            if !sentence.is_empty() {
                text.push(' ');
                text.push_str(&sentence);
            }
        }
        let mut once = ability.is_once_each_turn();
        match ability.condition() {
            // "Activate only during your turn and only once each turn."
            Some(Condition::TurnOf(Players::You)) => {
                let limit = if std::mem::take(&mut once) {
                    " and only once each turn"
                } else {
                    ""
                };
                let _ = write!(text, " Activate only during your turn{limit}.");
            }
            Some(&condition) => {
                let condition = self.condition(condition);
                let _ = write!(text, " Activate only if {condition}.");
            }
            None => {}
        }
        if once {
            text.push_str(" Activate only once each turn.");
        }
        text.push_str(super::paid::no_more_than(ability.limit()));
        if ability.timing() == Timing::Sorcery {
            text.push_str(" Activate only as a sorcery.");
        }
        if ability.timing() == Timing::AsInstant {
            text.push_str(" Activate only as an instant.");
        }
    }

    /// The reminder text of boast, exhaust or power-up, which a face prints after the first
    /// ability with that keyword only.
    pub(super) fn limit_reminder(&self, ability: &Ability, text: &mut String) {
        let reminder = match ability.limit() {
            Limit::Boast => {
                "(Activate only if this creature attacked this turn and only once each turn.)"
            }
            Limit::Exhaust => "(Activate each exhaust ability only once.)",
            Limit::PowerUp => {
                "(Activate each power-up ability only once. Reduce the cost by its mana cost if \
                 it entered this turn.)"
            }
            Limit::None
            | Limit::OnceEachTurn
            | Limit::FirstTimeEachTurn
            | Limit::TwiceEachTurn
            | Limit::ThriceEachTurn
            | Limit::DoOnceEachTurn
            | Limit::Once => return,
        };
        // An ability rendered on its own, not from its place on a face, has its reminder.
        let first = self.face.is_none_or(|face| {
            face.abilities
                .iter()
                .position(|other| std::ptr::eq(other, ability))
                .is_none_or(|at| {
                    face.abilities[..at]
                        .iter()
                        .all(|other| other.limit() != ability.limit())
                })
        });
        if first {
            text.push(' ');
            text.push_str(reminder);
        }
    }

    /// The sentence offering a spell's alternative cost, with its condition when printed.
    pub(super) fn alternative_casting(
        &mut self,
        cost: Cost,
        condition: Option<&Condition>,
        as_instant: bool,
    ) -> String {
        let mut actions = self.cost_actions(cost);
        if !cost.mana.is_zero() {
            actions.insert(0, format!("pay {}", mana_text(cost.mana)));
        }
        // "If this spell is the first spell you've cast this game, you may cast it ...": the
        // condition has said "this spell" already.
        let said_spell = matches!(
            condition,
            Some(Condition::Compare(
                Amount::Tally(
                    Players::You,
                    crate::Tally::SpellsCast,
                    crate::Span::ThisGame
                ),
                ..
            ))
        );
        let payment = if actions.is_empty() {
            let it = if said_spell { "it" } else { "this spell" };
            if as_instant {
                format!("cast {it} without paying its mana cost and as though it had flash")
            } else {
                format!("cast {it} without paying its mana cost")
            }
        } else if as_instant {
            format!(
                "{} rather than pay this spell's mana cost and cast it as though it had flash",
                list(&actions, "and")
            )
        } else {
            format!(
                "{} rather than pay this spell's mana cost",
                list(&actions, "and")
            )
        };
        match condition {
            Some(Condition::Compare(
                Amount::Tally(Players::You, crate::Tally::SpellsCast, crate::Span::ThisGame),
                Comparison::Equal,
                Amount::Fixed(0),
            )) => format!(
                "If this spell is the first spell you've cast this game, you may {payment}."
            ),
            Some(Condition::Not(Condition::TurnOf(Players::You))) => {
                format!("If it's not your turn, you may {payment}.")
            }
            Some(condition) => format!("If {}, you may {payment}.", self.condition(*condition)),
            None => format!("You may {payment}."),
        }
    }

    /// A cost as it is written before the colon
    /// ([CR 602.1a](https://yawgatog.com/resources/magic-rules/#R6021a)): "{2}, {T}",
    /// "{T}, Sacrifice this land", "+2", "Waterbend {3}".
    pub(super) fn cost_text(&mut self, cost: &Cost) -> String {
        if let Some(loyalty) = cost.loyalty_change() {
            // A minus sign, as printed, rather than a hyphen.
            return match loyalty {
                0 => "0".to_owned(),
                l if l > 0 => format!("+{l}"),
                l => format!("\u{2212}{}", l.unsigned_abs()),
            };
        }
        if cost.is_loyalty() {
            return "\u{2212}X".to_owned();
        }
        let mut parts = Vec::new();
        if matches!(
            cost.measure(),
            Some(Measure::ForGeneric(_) | Measure::ForGenericX)
        ) {
            parts.push(format!("Waterbend {}", mana_text(cost.mana)));
        } else if !cost.mana.is_zero() {
            // A two-color cost reads in its pair's order, "{3}{G}{W}", as a mana cost does.
            parts.push(mana_text(cost.mana));
        }
        parts.extend(self.cost_actions(*cost).iter().map(|a| capitalized(a)));
        if parts.is_empty() {
            "{0}".to_owned()
        } else {
            parts.join(", ")
        }
    }

    /// What paying a cost does besides its mana, each part as an instruction: "{T}",
    /// "sacrifice this land", "exile six cards from your graveyard", "pay 3 life".
    pub(super) fn cost_actions(&mut self, cost: Cost) -> Vec<String> {
        let mut actions: Vec<String> = cost
            .parts()
            .iter()
            .filter_map(|&part| self.cost_part(part))
            .collect();
        // "Exile this card and two other cards named [name] from your graveyard": the card and
        // the others leave the same zone, which the text says once.
        if let [
            CostPart::This(CostAction::Exile),
            CostPart::Chosen(CostAction::Exile, others),
        ] = cost.parts()
            && others.other
            && others.zone == Zone::Graveyard
            && let [this, rest] = actions.as_slice()
            && let Some(this) = this.strip_suffix(" from your graveyard")
            && let Some(rest) = rest.strip_prefix("exile ")
        {
            actions = vec![format!("{this} and {rest}")];
        }
        // "Sacrifice this creature and any number of other creatures" has one verb.
        if cost.sacrifices_this_and_others()
            && let Some(at) = actions
                .iter()
                .position(|a| a.starts_with("sacrifice any number"))
            && at > 0
            && let Some(others) = actions[at].strip_prefix("sacrifice ")
        {
            actions[at - 1] = format!("{} and {others}", actions[at - 1]);
            actions.remove(at);
        }
        if let Some(both) = self.this_and_others_exiled(cost.parts(), &actions) {
            actions = vec![both];
        }
        actions
    }

    /// A cost's parts as "by" introduces them: "discarding a card". Each is its instruction
    /// ([`Self::cost_actions`]) with the verb as a gerund.
    pub(super) fn cost_gerunds(&mut self, cost: Cost) -> Vec<String> {
        let gerund = |action: String| {
            let (verb, rest) = action.split_once(' ').unwrap_or((&action, ""));
            let stem = match verb {
                "tap" | "untap" => format!("{verb}p"),
                _ => verb.strip_suffix('e').unwrap_or(verb).to_owned(),
            };
            format!("{stem}ing {rest}")
        };
        self.cost_actions(cost).into_iter().map(gerund).collect()
    }

    /// One part of a cost as an instruction. Parts printed elsewhere, such as a loyalty
    /// change or a restriction on spending mana for X, return `None`.
    pub(super) fn cost_part(&mut self, part: CostPart) -> Option<String> {
        Some(match part {
            CostPart::This(CostAction::Tap) => "{T}".to_owned(),
            CostPart::This(CostAction::Untap) => "{Q}".to_owned(),
            CostPart::This(CostAction::Sacrifice) => format!("sacrifice {}", self.this),
            CostPart::This(CostAction::ReturnToHand) => self.this_returned(),
            CostPart::This(CostAction::Bottom) => self.this_bottomed(),
            CostPart::This(CostAction::Discard) => "discard this card".to_owned(),
            // An ability that works only in the hand or graveyard names that zone.
            CostPart::This(CostAction::Exile) => match self.ability.as_ref().map(Ability::zones) {
                Some(crate::ZoneSet::HAND) => "exile this card from your hand".to_owned(),
                Some(crate::ZoneSet::GRAVEYARD) => "exile this card from your graveyard".to_owned(),
                _ => format!("exile {}", self.this),
            },
            CostPart::This(CostAction::Reveal) => self.this_revealed(),
            CostPart::This(CostAction::RevealChoice) => "reveal the creature type you chose".into(),
            CostPart::This(CostAction::Choose) => format!("choose {}", self.this),
            CostPart::This(CostAction::Exert) => format!("exert {}", self.this),
            CostPart::This(CostAction::Unattach) => format!("unattach {}", self.this),
            CostPart::This(CostAction::RemoveCounter(Some(kind))) => {
                format!(
                    "remove {} counter from {}",
                    with_article(kind.name()),
                    self.this
                )
            }
            CostPart::This(CostAction::RemoveCounter(None)) => {
                format!("remove a counter from {}", self.this)
            }
            CostPart::This(CostAction::RemoveCounters(kind, removed)) => format!(
                "remove {} {}counters from {}",
                removed_words(removed, self.ability.map_or(0, |ability| ability.least_x())),
                kind.map_or_else(String::new, |kind| format!("{} ", kind.name())),
                self.this
            ),
            CostPart::This(CostAction::PutCounters(kind, n)) => format!(
                "put {} on {}",
                if n == 1 {
                    format!("{} counter", with_article(kind.name()))
                } else {
                    format!("{} {} counters", number(n), kind.name())
                },
                self.this
            ),
            CostPart::Chosen(..) if let Some(words) = evidence_words(part) => words,
            CostPart::Chosen(action, chosen) => return self.chosen(action, chosen),
            CostPart::Materials(chosen) => return self.materials(chosen),
            CostPart::Choose(objects) => return self.chooses(*objects),
            CostPart::Loyalty(_) | CostPart::LoyaltyX | CostPart::This(CostAction::Process) => {
                return None;
            }
            CostPart::Life(n) => format!("pay {n} life"),
            CostPart::LifeX => "pay X life".to_owned(),
            CostPart::LifeFor(&amount) => format!("pay {}", self.quantity(amount, "life")),
            CostPart::ManaForOthersInGraveyard(&filter) => self.graveyard_payment(filter),
            CostPart::GenericFor(&amount) => format!("pay {}", self.generic_for(amount)),
            // "Pay {E}{E}: Put an exalted counter on target creature you control."
            CostPart::PayCounters(kind, n) => format!("pay {}", counter_payment(kind, n)),
            CostPart::PayCountersFor(kind, &amount) => self.pay_counters_for(kind, amount),
            CostPart::PayCountersX(kind) => format!("pay {}", x_counter_payment(kind)),
            CostPart::DiscardHand => "discard your hand".to_owned(),
            CostPart::DiscardAtRandom(1) => "discard a card at random".to_owned(),
            CostPart::DiscardAtRandom(n) => format!("discard {} cards at random", number(n)),
            CostPart::Granter(CostAction::Tap) => format!("tap {}", self.name),
            CostPart::Granter(CostAction::Sacrifice) => format!("sacrifice {}", self.name),
            CostPart::Granter(CostAction::Unattach) => format!("unattach {}", self.name),
            CostPart::Granter(_) => format!("exile {}", self.name),
            CostPart::SpendOnlyOnX(_) => return None,
            // What X is follows the effect (`Ctx::paragraph_here`).
            CostPart::GenericMana(_) if self.mana_totaled => return None,
            CostPart::GenericMana(_) => "{X}".to_owned(),
            CostPart::ItsManaCost | CostPart::PaidCardManaCost => "pay its mana cost".to_owned(),
            CostPart::Behold(&quality) => format!("behold {}", self.beheld(quality)),
            CostPart::Mill(1) => "mill a card".to_owned(),
            CostPart::Mill(n) => format!("mill {} cards", number(n)),
            // "blight 2 or pay {1}": an alternative of mana alone is paid, and each other is
            // its instructions.
            CostPart::OneOf(costs) => {
                // "Forage" stands for its two ways, which lead the choice.
                let forage = part.is_forage();
                let mut each: Vec<String> =
                    forage.then(|| "forage".to_owned()).into_iter().collect();
                each.extend(costs.iter().skip(if forage { 2 } else { 0 }).map(|c| {
                    if c.parts().is_empty() {
                        format!("pay {}", mana_text(c.mana))
                    } else if matches!(
                        c.measure(),
                        Some(Measure::ForGeneric(_) | Measure::ForGenericX)
                    ) {
                        format!("waterbend {}", mana_text(c.mana))
                    } else if c.mana.is_zero() {
                        list(&self.cost_actions(*c), "and")
                    } else {
                        self.cost_text(c)
                    }
                }));
                list(&each, "or")
            }
        })
    }

    /// A cost part that acts on objects its payer chooses: "sacrifice another creature",
    /// "exile a blue card from your hand", "tap any number of untapped creatures you
    /// control with total power 5 or greater".
    #[allow(clippy::too_many_lines, reason = "one arm per action and zone")]
    fn chosen(&mut self, action: CostAction, chosen: Chosen) -> Option<String> {
        if let CostAction::PutCounters(kind, n) = action {
            return self.put_counters(kind, n, chosen);
        }
        if let CostAction::RemoveCounter(kind) = action {
            let counters = self.counters_among(kind, chosen)?;
            return Some(format!("remove {counters} you control"));
        }
        if action == CostAction::Process {
            return exiles::process(chosen);
        }
        let verb = match action {
            CostAction::Tap => "tap",
            CostAction::Untap => "untap",
            CostAction::Sacrifice => "sacrifice",
            CostAction::ReturnToHand => "return",
            CostAction::Bottom => "put",
            CostAction::Discard => "discard",
            CostAction::Exile => "exile",
            CostAction::Reveal | CostAction::RevealChoice => "reveal",
            CostAction::Choose => "choose",
            CostAction::Exert => "exert",
            CostAction::Unattach => "unattach",
            CostAction::RemoveCounters(..) => "remove counters from",
            CostAction::RemoveCounter(_) | CostAction::PutCounters(..) | CostAction::Process => {
                unreachable!("said by `counters_among`, `put_counters` or `process`")
            }
        };
        let kind = match chosen.zone {
            Zone::Stack => Kind::Spell,
            Zone::Battlefield | Zone::Nowhere => Kind::Permanent,
            Zone::Library
            | Zone::Hand
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command => Kind::Card(None),
        };
        let from = match chosen.zone {
            Zone::Library | Zone::Graveyard | Zone::Exile => {
                format!(" from your {}", zone_name(chosen.zone))
            }
            Zone::Hand if action != CostAction::Discard => " from your hand".to_owned(),
            Zone::Stack => " you control".to_owned(),
            Zone::Hand
            | Zone::Battlefield
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command => String::new(),
        };
        // "Tap two untapped creatures and/or lands you control": more than one taken from
        // either of two card types.
        if action == CostAction::Tap
            && matches!(chosen.measure, Measure::Count(2..))
            && let Filter::AnyOf(kinds) = chosen.filter
            && kinds.iter().all(|kind| matches!(kind, Filter::Types(_)))
        {
            return Some(format!("tap {}", self.untapped_things(chosen)));
        }
        let mut noun = self.noun(chosen.filter, kind);
        // "Tap an untapped Ally you control": a player pays with a permanent they control that
        // can still be tapped (see CR 118.3).
        if matches!(
            chosen.measure,
            Measure::Count(_) | Measure::ExactlyX | Measure::AtLeast(0)
        ) {
            if action == CostAction::Tap {
                noun.of_yours("untapped");
            } else if action == CostAction::Untap {
                noun.of_yours("tapped");
            }
        }
        if let Measure::TotalPower(n) = chosen.measure {
            return Some(self.total_power(verb, &noun.plural(kind), chosen.other, n));
        }
        let things = (self.one_for_each_kind(chosen, kind))
            .or_else(|| Self::chosen_nouns(chosen, &noun, kind))?;
        if action == CostAction::ReturnToHand {
            let hand = if chosen.measure == Measure::Count(1) {
                "its owner's hand"
            } else {
                "their owners' hands"
            };
            // The filter may already say whose they are: "a tapped creature you control".
            let yours = if super::references::mentions_owner(chosen.filter) {
                ""
            } else {
                " you control"
            };
            return Some(format!("{verb} {things}{yours} to {hand}"));
        }
        // "with four or more card types among them" follows where the cards come from.
        let among = match chosen.measure {
            Measure::CardTypes(n) => format!(" with {} or more card types among them", number(n)),
            Measure::TotalManaValue(n) => format!(" with total mana value {n} or greater"),
            Measure::TotalManaValueX => " with total mana value X".to_owned(),
            Measure::SharedColor(_) => " that share a color".to_owned(),
            Measure::Count(_)
            | Measure::TotalPower(_)
            | Measure::ForGeneric(_)
            | Measure::ForGenericX
            | Measure::ForMana
            | Measure::AtLeast(_)
            | Measure::DifferentNames(_)
            | Measure::SameName(_)
            | Measure::EachOf(_)
            | Measure::UpTo(_)
            | Measure::All
            | Measure::ExactlyX
            // Only evidence of a spell's targets has it, whose words are above.
            | Measure::TargetsManaValue => String::new(),
        };
        Some(format!("{verb} {things}{from}{among}"))
    }

    /// "blight 2" (see CR 701.68a), or "put a +1/+1 counter on a creature you control".
    fn put_counters(&mut self, kind: CounterKind, n: u8, chosen: Chosen) -> Option<String> {
        if chosen == blight_chosen() && kind == CounterKind::MinusOne {
            return Some(format!("blight {n}"));
        }
        let things = self.chosen_things(chosen, Kind::Permanent)?;
        let counters = if n == 1 {
            format!("{} counter", with_article(kind.name()))
        } else {
            format!("{} {} counters", number(n), kind.name())
        };
        Some(format!("put {counters} on {things} you control"))
    }

    /// "two +1/+1 counters from among artifacts", or with no kind "six counters from among
    /// creatures".
    fn counters_among(&mut self, kind: Option<CounterKind>, chosen: Chosen) -> Option<String> {
        let kind = kind.map_or_else(String::new, |kind| format!("{} ", kind.name()));
        let (counters, single) = match chosen.measure {
            Measure::Count(n) => (
                counted(n, &format!("{kind}counter"), &format!("{kind}counters")),
                n == 1,
            ),
            Measure::ExactlyX => (format!("{} {kind}counters", self.x_among()), false),
            _ => return None,
        };
        let permanents = self.noun(chosen.filter, Kind::Permanent);
        // "Remove a +1/+1 counter from a creature you control".
        if single {
            let permanent = permanents.indefinite(Kind::Permanent);
            return Some(format!("{counters} from {permanent}"));
        }
        let other = if chosen.other { "other " } else { "" };
        // "From among other artifacts, creatures, and planeswalkers": the kinds are listed with
        // "and", since the counters may come from several of them.
        let permanents = if let Filter::Types(types) = chosen.filter
            && let kinds = super::words::types(types)
            && kinds.len() > 1
        {
            let kinds: Vec<String> = kinds.iter().map(|kind| format!("{kind}s")).collect();
            list(&kinds, "and")
        } else {
            permanents.plural(Kind::Permanent)
        };
        Some(format!("{counters} from among {other}{permanents}"))
    }

    /// What a cost that taps a number of permanents taps: "two untapped creatures and/or
    /// Treasures you control".
    pub(super) fn untapped_things(&mut self, chosen: Chosen) -> String {
        let kind = Kind::Permanent;
        let Measure::Count(n) = chosen.measure else {
            unreachable!("the load check accepts only a number of permanents")
        };
        let kinds = if let Filter::AnyOf(kinds) = chosen.filter {
            kinds
        } else {
            &[chosen.filter]
        };
        let nouns: Vec<String> = (kinds.iter())
            .map(|&filter| {
                // "You control" is said once, after the nouns.
                let noun = (self.noun_without_you(filter, kind))
                    .unwrap_or_else(|| self.noun(filter, kind));
                if n == 1 {
                    noun.singular(kind)
                } else {
                    noun.plural(kind)
                }
            })
            .collect();
        let (many, joined) = if n == 1 {
            let one = if chosen.other { "another" } else { "an" };
            (one.to_owned(), nouns.join(" or "))
        } else if chosen.other {
            (format!("{} other", number(n)), nouns.join(" and/or "))
        } else {
            (number(n), nouns.join(" and/or "))
        };
        format!("{many} untapped {joined} you control")
    }

    /// "three other nonland permanents": what an effect offers to have sacrificed, named as a
    /// sacrifice cost names it.
    pub(super) fn sacrificed_things(&mut self, chosen: Chosen) -> String {
        self.chosen_things(chosen, Kind::Permanent)
            .unwrap_or_default()
    }

    fn chosen_things(&mut self, chosen: Chosen, kind: Kind) -> Option<String> {
        let noun = self.noun(chosen.filter, kind);
        (self.one_for_each_kind(chosen, kind)).or_else(|| Self::chosen_nouns(chosen, &noun, kind))
    }

    /// As many of `noun` as `chosen` measures: "a creature", "another creature", "two other
    /// creatures".
    fn chosen_nouns(chosen: Chosen, noun: &Noun, kind: Kind) -> Option<String> {
        Some(match chosen.measure {
            Measure::Count(1) if chosen.other => format!("another {}", noun.singular(kind)),
            // The last left to choose of several with different names is one like any other.
            Measure::Count(1) | Measure::DifferentNames(1) | Measure::SameName(1) => {
                noun.indefinite(kind)
            }
            Measure::Count(n) if chosen.other => {
                format!("{} other {}", number(n), noun.plural(kind))
            }
            // That they share a color is said after the hand they come from.
            Measure::Count(n) | Measure::SharedColor(n) => {
                counted(n, &noun.singular(kind), &noun.plural(kind))
            }
            Measure::TotalPower(n) => format!(
                "any number of {}untapped {} with total power {n} or more",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            Measure::CardTypes(_) | Measure::TotalManaValue(_) | Measure::TargetsManaValue => {
                format!(
                    "any number of {}{}",
                    if chosen.other { "other " } else { "" },
                    noun.plural(kind)
                )
            }
            Measure::All => format!(
                "all {}{} you control",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            Measure::AtLeast(0) => format!(
                "any number of {}{}",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            Measure::AtLeast(n) => format!("{} or more {}", number(n), noun.plural(kind)),
            Measure::DifferentNames(n) => {
                format!("{} {} with different names", number(n), noun.plural(kind))
            }
            Measure::SameName(n) => {
                format!("{} {} with the same name", number(n), noun.plural(kind))
            }
            Measure::TotalManaValueX => format!(
                "one or more {}{}",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            // Harmonize's "up to one untapped creature".
            Measure::UpTo(1) => format!("up to one untapped {}", noun.singular(kind)),
            Measure::UpTo(n) => format!("up to {} untapped {}", number(n), noun.plural(kind)),
            Measure::ExactlyX => format!(
                "X {}{}",
                if chosen.other { "other " } else { "" },
                noun.plural(kind)
            ),
            // Each kind has a noun of its own ([`Ctx::one_for_each_kind`]).
            Measure::EachOf(_)
            | Measure::ForGeneric(_)
            | Measure::ForGenericX
            | Measure::ForMana => return None,
        })
    }

    /// Craft's materials as its reminder text says them: "exile a creature you
    /// control or a creature card from your graveyard", "exile three creatures you control
    /// and/or creature cards from your graveyard".
    fn materials(&mut self, chosen: Chosen) -> Option<String> {
        // The keyword line has just named each of them.
        if let Measure::EachOf(kinds) = chosen.measure {
            let four = number(u8::try_from(kinds.len()).ok()?);
            return Some(format!(
                "exile the {four} from among permanents you control and/or cards in your graveyard"
            ));
        }
        // The materials are never the object the cost is on, which the cost exiles itself.
        let chosen = Chosen {
            other: false,
            ..chosen
        };
        let mut permanents = self.chosen_things(chosen, Kind::Permanent)?;
        // With no type to tell them from the permanent itself, the reminder text says "one or
        // more other permanents you control".
        if let (Measure::AtLeast(n), Filter::Any) = (chosen.measure, chosen.filter) {
            permanents = format!("{} or more other permanents", number(n));
        }
        let card = Kind::Card(None);
        let noun = self.noun(chosen.filter, card);
        Some(if chosen.measure == Measure::Count(1) {
            let card = noun.indefinite(card);
            format!("exile {permanents} you control or {card} from your graveyard")
        } else {
            let cards = noun.plural(card);
            format!("exile {permanents} you control and/or {cards} from your graveyard")
        })
    }
}

/// A cost as Oracle text writes it: "{2}, {T}", "Sacrifice three creatures", "Pay 3 life".
pub fn render_cost(cost: &Cost) -> String {
    Ctx::bare(AbilityKind::Spell).cost_text(cost)
}

/// The counters a cost removes from among its player's permanents, without saying whose they
/// are: "two +1/+1 counters from among artifacts". No kind is counters of any kinds. Read through
/// text changes.
pub fn render_counters_among(
    kind: Option<CounterKind>,
    chosen: Chosen,
    words: &Words,
) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    ctx.counters_among(kind, chosen)
}

/// What a cost that taps a number of permanents that `filter` accepts taps, read through text
/// changes: "two untapped creatures and/or Treasures you control".
pub fn render_tapped_permanents(filter: Filter, n: u8, words: &Words) -> String {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Spell)
    };
    ctx.untapped_things(Chosen {
        zone: Zone::Battlefield,
        filter,
        other: false,
        measure: Measure::Count(n),
    })
}

/// What a cost that untaps permanents untaps, read through text changes: "two tapped creatures you
/// control".
pub fn render_untapped_permanents(chosen: Chosen, words: &Words) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(AbilityKind::Activated)
    };
    let untaps = ctx.chosen(CostAction::Untap, chosen)?;
    untaps.strip_prefix("untap ").map(ToOwned::to_owned)
}

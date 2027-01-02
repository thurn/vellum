//! The template of a cost ([`Cost`]) as it is written before an activated ability's colon
//! or after "as an additional cost to cast this spell".

mod beheld;
pub use beheld::{render_beheld, render_beheld_objects};
mod blight;
mod chosen;
mod counted_mana;
mod counters;
mod either;
mod exiles;
mod nouns;
pub(super) mod prompts;
mod total_power;

pub(super) use blight::{blight_reminder, says_blight_limit};
pub(super) use counters::paid;
pub use counters::{counter_payment, own_counters_paid, render_counters_taken};
use counters::{removed_words, removes_one_or_more, x_counter_payment};
use exiles::evidence_words;
pub(super) use exiles::processed;
pub use prompts::{
    render_cost_cards, render_cost_permanents, render_cost_spells, render_materials,
    render_untapped_permanents,
};

use super::Ctx;
use super::filters::{Kind, zone_name};
use super::words::{capitalized, list, mana_text, number, with_article};
use crate::Filter;
use crate::ability::{Ability, Limit, Timing};
use crate::cost::{Chosen, Cost, CostAction, CostPart, Measure, Removed};
use crate::effect::{Amount, Comparison, Condition, Players};
use crate::ids::Zone;
use crate::{AbilityKind, CounterKind, TurnPhase, TurnPoint, Words, ZoneSet};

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
        if let Some(color) = ability.cost().spend_only_on_x()
            // Each mode of a modal ability says it ([`Self::modal_paragraph`]).
            && ability.modes().is_none()
        {
            text.push(' ');
            text.push_str(&super::words::x_spending_restriction(color));
        }
        if ability.spends_only_mana_of_chosen_color() {
            text.push_str(" Spend only mana of the chosen color to activate this ability.");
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
        // "Any player may activate this ability but only during their draw step", where the step
        // is that of the player who activates, or "but only during any upkeep step".
        let their_step = match ability.condition() {
            Some(
                Condition::During {
                    turn: Some(Players::You),
                    ..
                }
                | Condition::During {
                    turn: None,
                    point: TurnPoint::Step(_),
                },
            ) if ability.is_for_any_player()
                && ability.zones() != ZoneSet::STACK
                && ability.limit() == Limit::None =>
            {
                when.as_deref()
            }
            _ => None,
        };
        if let Some(when) = their_step {
            let when = when.replace("your", "their");
            let _ = write!(
                text,
                " Any player may activate this ability but only {when}."
            );
        } else {
            text.push_str(&super::paid::who_may_activate(ability, &self.this));
        }
        // "Activate only during your upkeep and only once each turn."
        let once_in_turn = matches!(ability.timing(), Timing::YourTurn | Timing::YourUpkeep)
            && ability.zones() != ZoneSet::EXILE
            && ability.condition().is_none()
            && !ability.is_for_opponents()
            && !super::paid::and_only_once(ability.limit()).is_empty();
        match ability.timing() {
            _ if ability.is_for_opponents() => {}
            Timing::YourTurn | Timing::YourUpkeep if once_in_turn => {
                let when = if ability.timing() == Timing::YourTurn {
                    "turn"
                } else {
                    "upkeep"
                };
                let once = super::paid::and_only_once(ability.limit());
                let _ = write!(text, " Activate only during your {when}{once}.");
            }
            Timing::Sorcery if one_sentence => {}
            Timing::Sorcery if once_too => {
                text.push_str(" Activate only as a sorcery and only once each turn.");
            }
            Timing::Sorcery => text.push_str(" Activate only as a sorcery."),
            // Said of an ability that a card gains as it is exiled.
            Timing::YourTurn if ability.zones() == ZoneSet::EXILE => {
                let _ = write!(
                    text,
                    " Activate only during your turn and only if {} is exiled.",
                    self.this
                );
            }
            Timing::YourTurn => text.push_str(" Activate only during your turn."),
            Timing::YourUpkeep => text.push_str(" Activate only during your upkeep."),
            // Suspend's special action says its timing in the keyword's own words.
            Timing::Instant | Timing::AsInstant | Timing::AsCastable => {}
        }
        match (ability.condition(), ability.limit()) {
            // Said already.
            _ if their_step.is_some()
                || once_in_turn
                || super::paid::is_for_hosts_controller(ability) => {}
            // "Activate only during your turn and only if there are at least three Zombie
            // creature cards in your graveyard."
            (Some(&Condition::All([Condition::TurnOf(Players::You), rest])), Limit::None) => {
                let rest = at_least(&self.condition(*rest));
                let _ = write!(text, " Activate only during your turn and only if {rest}.");
            }
            // "You can't activate this ability during combat."
            (Some(&condition), Limit::None) if is_outside_combat(condition) => {
                text.push_str(" You can't activate this ability during combat.");
            }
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
        self.no_more_times(ability, text);
        if !reduced_first {
            self.reduction_sentence(ability, text);
        }
        self.limit_reminder(ability, text);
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
                let when = self.turn_point(condition);
                if let Some(when) = when.filter(|_| ability.is_for_any_player()) {
                    // "Any player may activate this ability but only during their turn before the
                    // end step."
                    let when = when.replace("your turn, ", "your turn ");
                    let when = when.replace("your turn", "their turn");
                    let _ = write!(
                        text,
                        " Any player may activate this ability but only {when}."
                    );
                } else {
                    let condition = self.condition(condition);
                    text.push_str(&super::paid::who_may_activate(ability, &self.this));
                    let _ = write!(text, " Activate only if {condition}.");
                }
            }
            None => text.push_str(&super::paid::who_may_activate(ability, &self.this)),
        }
        if once {
            text.push_str(" Activate only once each turn.");
        }
        self.no_more_times(ability, text);
        if ability.timing() == Timing::Sorcery {
            text.push_str(" Activate only as a sorcery.");
        }
        if ability.timing() == Timing::AsInstant {
            text.push_str(" Activate only as an instant.");
        }
    }

    /// " Activate no more than twice each turn." or " Activate no more times each turn than [amount]."
    fn no_more_times(&mut self, ability: &Ability, text: &mut String) {
        use std::fmt::Write as _;
        text.push_str(super::paid::no_more_than(ability.limit()));
        if let Some(amount) = ability.limit_amount() {
            let _ = write!(
                text,
                " Activate no more times each turn than {}.",
                self.amount(*amount)
            );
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
            | Limit::EachTurnUpToAmount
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
        let mut actions: Vec<String> = self
            .cost_actions(cost)
            .into_iter()
            .map(|action| match action.strip_prefix("an opponent gains ") {
                // After "you may", a declarative clause needs a causative verb ("you may have
                // an opponent gain 3 life"), while dashed costs such as splice keep "An opponent
                // gains 5 life."
                Some(rest) => format!("have an opponent gain {rest}"),
                None => action,
            })
            .collect();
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
        if let Some(either) = self.either_beside_shared(cost) {
            return either;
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
        // "Sacrifice this creature and a creature named Spitting Drake" has one verb.
        if let [
            CostPart::This(CostAction::Sacrifice),
            CostPart::Chosen(CostAction::Sacrifice, _),
        ] = cost.parts()
            && let [this, rest] = actions.as_slice()
            && let Some(rest) = rest.strip_prefix("sacrifice ")
        {
            actions = vec![format!("{this} and {rest}")];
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

    /// What a cost does to the permanent that granted its ability ([`CostPart::Granter`]).
    fn granter_part(&self, action: CostAction) -> String {
        let name = &self.name;
        match action {
            CostAction::Tap => format!("tap {name}"),
            CostAction::Sacrifice => format!("sacrifice {name}"),
            CostAction::Unattach => format!("unattach {name}"),
            CostAction::RemoveCounters(Some(kind), Removed::All) => {
                format!("remove all {} counters from {name}", kind.name())
            }
            _ => format!("exile {name}"),
        }
    }

    /// One part of a cost as an instruction. Parts printed elsewhere, such as a loyalty
    /// change or a restriction on spending mana for X, return `None`.
    pub(super) fn cost_part(&mut self, part: CostPart) -> Option<String> {
        if part.chooses_exiled_x() {
            // The effect names the card ([`Ctx::paid_noun`]).
            return None;
        }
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
            CostPart::This(CostAction::RevealChosenOpponent) => {
                "reveal the player you chose".into()
            }
            CostPart::This(CostAction::Choose) => format!("choose {}", self.this),
            CostPart::This(CostAction::Exert) => format!("exert {}", self.this),
            CostPart::This(CostAction::Unattach) => format!("unattach {}", self.this),
            CostPart::This(CostAction::PutOnTop) => {
                format!("put {} on top of its owner's library", self.this)
            }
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
            // The filter names one card, so no count or article goes before it.
            CostPart::Chosen(CostAction::Discard, chosen)
                if chosen.filter == crate::Filter::LastCardDrawnThisTurn =>
            {
                "discard the last card you drew this turn".to_owned()
            }
            CostPart::Chosen(action, chosen) => return self.chosen(action, chosen),
            CostPart::Materials(chosen) => return self.materials(chosen),
            CostPart::Choose(objects) => return self.chooses(*objects),
            CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::This(
                CostAction::Process
                | CostAction::PutExiledWithThis
                | CostAction::RemoveCountersFromOne
                | CostAction::PutXCounters(_)
                | CostAction::ExileAny
                | CostAction::ExileFromOneGraveyard
                | CostAction::BeamUp { .. },
            ) => {
                return None;
            }
            CostPart::Life(n) => format!("pay {n} life"),
            CostPart::OpponentGainsLife(n) => format!("an opponent gains {n} life"),
            CostPart::EachOtherPlayerGainsLife(n) => {
                format!("have each other player gain {n} life")
            }
            CostPart::TargetOpponentDraws(n) => {
                format!(
                    "have target opponent draw {} cards",
                    super::words::number(n)
                )
            }
            CostPart::LifeX => "pay X life".to_owned(),
            CostPart::LifeFor(&amount) => format!("pay {}", self.quantity(amount, "life")),
            CostPart::ManaForOthersInGraveyard(&filter) => self.graveyard_payment(filter),
            CostPart::GenericFor(&amount) => format!("pay {}", self.generic_for(amount)),
            CostPart::ManaForEach(color, &amount) => self.mana_for_each(color, amount),
            // "Pay {E}{E}: Put an exalted counter on target creature you control."
            CostPart::PayCounters(kind, n) => format!("pay {}", counter_payment(kind, n)),
            CostPart::PayCountersFor(kind, &amount) => self.pay_counters_for(kind, amount),
            CostPart::PayCountersX(kind) => format!("pay {}", x_counter_payment(kind)),
            CostPart::DiscardHand => "discard your hand".to_owned(),
            CostPart::RevealHand => "reveal your hand".to_owned(),
            CostPart::GetPoison(1) => "get a poison counter".to_owned(),
            CostPart::GetPoison(n) => format!("get {} poison counters", number(n)),
            CostPart::StickerKicker => {
                "get {TK}, then you may put a sticker on this spell".to_owned()
            }
            CostPart::DiscardAtRandom(1) => "discard a card at random".to_owned(),
            CostPart::DiscardAtRandom(n) => format!("discard {} cards at random", number(n)),
            CostPart::DiscardAtRandomX => "discard X cards at random".to_owned(),
            CostPart::RollDie(sides) => format!("roll a d{sides}"),
            CostPart::Granter(action) => self.granter_part(action),
            CostPart::UnattachFromSource(filter) => {
                let kind = super::filters::Kind::Permanent;
                let noun = self.noun(*filter, kind).singular(kind);
                format!("unattach {} from {}", with_article(&noun), self.this)
            }
            CostPart::SpendOnlyOnX(_) | CostPart::SpendOnlyOnXColors(_) => return None,
            // What X is follows the effect (`Ctx::paragraph_here`).
            CostPart::GenericMana(_) if self.mana_totaled => return None,
            // Beside mana the card prints, a number of objects is an increase, said after the
            // effect ([`Ctx::define_cost_x`]).
            CostPart::GenericMana(&Amount::Count(_))
                if (self.ability).is_some_and(|ability| !ability.cost().mana.is_zero()) =>
            {
                return None;
            }
            // "X is twice the mana value of that spell": one {X}, of the ability's target.
            CostPart::GenericMana(&Amount::Times(
                2,
                &Amount::ManaValue(crate::Objects::Target(_)),
            )) => "{X}".to_owned(),
            // "{X}{X}": each {X} is the number the card defines.
            CostPart::GenericMana(&Amount::Times(n, _)) => "{X}".repeat(usize::from(n)),
            CostPart::GenericMana(_) => "{X}".to_owned(),
            CostPart::ItsManaCost | CostPart::PaidCardManaCost => "pay its mana cost".to_owned(),
            // "Pay enchanted creature's mana cost".
            CostPart::ManaCostOf(&of) => format!("pay {}'s mana cost", self.objects(of)),
            CostPart::Behold(&quality) => format!("behold {}", self.beheld(quality)),
            CostPart::BeholdAndExile(&q) => format!("behold {} and exile it", self.beheld(q)),
            CostPart::BeholdMany { .. } => self.beholds_many(part.beheld()?),
            CostPart::Mill(1) => "mill a card".to_owned(),
            CostPart::Mill(n) => format!("mill {} cards", number(n)),
            CostPart::ExileTop(n) => exiles::top(n),
            CostPart::ExileTopOfGraveyard { count, filter } => self.graveyard_top(count, filter),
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
}

/// A cost as Oracle text writes it: "{2}, {T}", "Sacrifice three creatures", "Pay 3 life".
pub fn render_cost(cost: &Cost) -> String {
    Ctx::bare(AbilityKind::Spell).cost_text(cost)
}

/// The counters a cost removes from among its player's permanents: "two +1/+1 counters from among
/// artifacts you control". No kind is counters of any kinds. Read through text changes.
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

/// "A counter from a permanent you control", what an ability that resolves asks its player to
/// remove one of "unless" something happens.
pub fn render_unless_counter(ability: &'static crate::Ability, words: &Words) -> Option<String> {
    let found = std::cell::Cell::new(None);
    for effect in ability.data_effects() {
        effect.any(&|instruction| {
            if let crate::Effect::Unless { cost, .. } = instruction
                && let [CostPart::Chosen(CostAction::RemoveCounter(kind), chosen)] = cost.parts()
            {
                found.set(Some((*kind, *chosen)));
                return true;
            }
            false
        });
    }
    let (kind, chosen) = found.get()?;
    render_counters_among(kind, chosen, words)
}

/// Whether `condition` holds at every point of a turn but its combat phase.
const fn is_outside_combat(condition: Condition) -> bool {
    matches!(
        condition,
        Condition::Not(Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        })
    )
}

/// "There are three or more ..." as a restriction words it: "there are at least three ...".
fn at_least(condition: &str) -> String {
    (condition.strip_prefix("there are "))
        .and_then(|rest| rest.split_once(" or more "))
        .map_or_else(
            || condition.to_owned(),
            |(number, what)| format!("there are at least {number} {what}"),
        )
}

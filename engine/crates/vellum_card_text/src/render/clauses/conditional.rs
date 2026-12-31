//! An instruction under an "if": where its condition is said, and its "otherwise".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{colors, list};
use super::conditionals;
use super::conditionals::{
    exact_power_of_changed, power_of_triggered_on_counter, power_within_colors, trails,
    trails_payment,
};
use super::shapes::greatest_power_of_all;
use super::{plays, prefix};
use crate::PlayerDesignation::CitysBlessing;
use crate::continuous::Governed;
use crate::effect::{Condition, Departure, Effect, Objects, Players, Regeneration};
use crate::filter::Filter;

impl Ctx {
    /// "If this spell was kicked, that creature can't be regenerated this turn and if it would
    /// die this turn, exile it instead": "that creature" says the target is one.
    fn no_way_back_if_paid(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::All(&[paid @ Condition::Paid(_), Condition::Is(target, filter)]) = condition
        else {
            return None;
        };
        let Effect::Sequence(
            &[
                Effect::ChangeRule {
                    rule,
                    duration: crate::Duration::EndOfTurn,
                },
                Effect::ExiledInstead {
                    objects,
                    of: Departure::Dying,
                },
            ],
        ) = *then
        else {
            return None;
        };
        if filter != Filter::Types(crate::Types::CREATURE)
            || !matches!(rule.what, Governed::Regenerate(of) if of == target)
            || objects != target
            || otherwise.is_some()
        {
            return None;
        }
        let paid = self.condition(paid);
        Some(vec![format!(
            "if {paid}, that creature can't be regenerated this turn and if it would die this \
             turn, exile it instead"
        )])
    }

    /// "Destroy target nonland permanent if another permanent with the same name is on the
    /// battlefield", "Counter target spell if it shares a color with a creature you control",
    /// "Counter target spell if it would destroy a land you control":
    /// the instruction names the target, then the condition asks about it (CR 608.2c).
    fn said_after_the_instruction(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (Condition::Is(target @ Objects::Target(_), _)
        | Condition::WouldDestroy {
            spell: target @ Objects::Target(_),
            ..
        }) = condition
        else {
            return None;
        };
        let (Effect::Destroy {
            objects,
            regeneration: Regeneration::Allowed,
        }
        | Effect::Counter(objects)) = *then
        else {
            return None;
        };
        if objects != target || otherwise.is_some() {
            return None;
        }
        let asked = match condition {
            Condition::Is(_, Filter::SharesNameWithAnother(&Filter::Any)) => {
                "another permanent with the same name is on the battlefield".to_owned()
            }
            Condition::Is(_, Filter::SharesColorWith(others)) => {
                let kind = Kind::Permanent;
                let other = self.noun(*others, kind).indefinite(kind);
                format!("it shares a color with {other}")
            }
            Condition::WouldDestroy { objects, .. } => {
                format!("it {}", self.would_destroy_what(objects, true))
            }
            _ => return None,
        };
        let mut clauses = self.effect(then);
        let last = clauses.last_mut()?;
        last.push_str(" if ");
        last.push_str(&asked);
        Some(clauses)
    }

    /// A conditional instruction, followed by its alternative when it has one.
    #[allow(clippy::too_many_lines, reason = "one arm per shape of condition")]
    pub(in crate::render) fn conditional(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Vec<String> {
        if let Some(clauses) = self.no_way_back_if_paid(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.destroy_if_colored(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.sacrificer_creates(condition, then, otherwise, previous) {
            return clauses;
        }
        if let Some(clauses) = self.said_after_the_instruction(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = plays::copy_if_cast(previous, condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.plays_freely_if(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.after_guess(condition, then, otherwise, previous) {
            return clauses;
        }
        if let Some(clauses) = self.unpreventable_by_rider(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.spent_mana_said_last(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.checked_before_moving(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self
            .pay_or_else(condition, then, otherwise)
            .or_else(|| self.assimilate_or_else(condition, then, otherwise))
            .or_else(|| self.copy_of_one_at_random(condition, then, otherwise))
            .or_else(|| self.otherwise_may(condition, then, otherwise, previous))
        {
            return clauses;
        }
        if let Some(clauses) = self
            .two_conditions(condition, then, otherwise, previous)
            .or_else(|| self.unless_forms(condition, then, otherwise, previous))
        {
            return clauses;
        }
        // When the effect acts on the same target it checks, introduce the target first:
        // "Counter target spell if it's blue."
        if otherwise.is_none()
            && let Condition::Is(target @ Objects::Target(spec), Filter::ColorWords(color_words)) =
                condition
            && !self.target_is_plural(spec)
            && let Effect::Counter(affected)
            | Effect::Destroy {
                objects: affected,
                regeneration: Regeneration::Allowed,
            } = *then
            && affected == target
        {
            let color = list(&colors(color_words.read(&self.words)), "or");
            let mut clauses = self.effect(then);
            clauses[0].push_str(" if it's ");
            clauses[0].push_str(&color);
            return clauses;
        }
        if otherwise.is_none()
            && let Condition::Is(Objects::AttachedTo, filter) = condition
            && let Some(clauses) = self.may_pay_if_attached(filter, then)
        {
            return clauses;
        }
        if let Some(clauses) = self.return_as_creatures(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.draw_instead_if_blessed(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.adds_under(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_if_paid(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.gained_if_absent(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_from_graveyard(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_you_choose(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_of_same(condition, then, otherwise) {
            return clauses;
        }
        let cast_trigger = self.trigger.is_some_and(|trigger| trigger.event.is_cast());
        let original = condition;
        let did = matches!(condition, Condition::Did);
        let or_else = super::super::words::or_else(condition);
        // After a clause about another player, the outcome of a condition about a card says
        // who acts: "If a card with the chosen name was milled this way, you draw two cards."
        // "If they do, you create a Lander token": another player paid, so "you" is said.
        let state_you = self.other_subject && matches!(condition, Condition::HasChosenName(_))
            || did
                && matches!(previous, Some(Effect::Unless { player, .. }) if *player != Players::You);
        let state_you = state_you || self.declined_by_another(condition, previous, then);
        // An X threshold adds a second batch of tokens to the first.
        let additional_tokens = otherwise.is_none()
            && matches!(condition, Condition::Compare(crate::Amount::X, ..))
            && matches!(
                previous,
                Some(Effect::CreateTokens {
                    count: crate::Amount::X,
                    ..
                })
            )
            && matches!(
                then,
                Effect::CreateTokens {
                    count: crate::Amount::X,
                    ..
                }
            );
        // After another player's guess, "Otherwise, you draw a card".
        let state_you = state_you
            || matches!(
                previous,
                Some(Effect::Choice(
                    crate::ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
                        | crate::ChoiceEffect::GuessChosenManaValue { .. }
                        | crate::ChoiceEffect::GuessAbove { .. }
                ))
            );
        let greatest = greatest_power_of_all(condition);
        let of_changed = (otherwise.is_none())
            .then(|| exact_power_of_changed(condition, then))
            .flatten();
        let within_colors = (otherwise.is_none())
            .then(|| power_within_colors(condition, then))
            .flatten()
            .map(|colors| format!("its power is less than or equal to {}", self.amount(colors)));
        let triggered_power = power_of_triggered_on_counter(condition, then);
        let trailing = greatest
            || of_changed.is_some()
            || within_colors.is_some()
            || triggered_power
            || trails(condition, otherwise);
        let after_payment = otherwise.is_none() && trails_payment(condition, then);
        // "Create a 1/1 white Cat creature token. Then if you have the city's blessing, ...":
        // a check of the city's blessing after another instruction starts its own sentence
        // with "Then", because that instruction can be what gives the blessing.
        let total = Self::counter_total_after(condition, previous);
        let blessing = matches!(condition, Condition::Holds(_, CitysBlessing));
        // The same for the total power of creatures the instruction before may have raised.
        let power = matches!(
            condition,
            Condition::Compare(crate::Amount::Power(Objects::All { .. }), ..)
        );
        let say_then = total.is_some() || previous.is_some() && (blessing || power);
        // A condition about the object's own counters names it, so the instruction after says
        // "it": "If there are no mining counters on this land, sacrifice it."
        let names_this = matches!(
            condition,
            Condition::Compare(crate::Amount::Counters(Objects::This, _), ..)
        );
        let named_target = self.destroyed_target_in_graveyard(condition, previous);
        let destroyed = self.was_destroyed(condition, previous);
        let condition = match &named_target {
            _ if greatest => "no other creature has greater power".to_owned(),
            // A destroyed creature that reached a graveyard died (CR 700.4).
            Some((_, name)) if name == "that creature" => format!("{name} dies this way"),
            Some((_, name)) => format!("{name} is put into a graveyard this way"),
            None => of_changed
                .or(within_colors)
                .or(total)
                .or_else(|| cant_sacrifice(condition, previous))
                .or_else(|| self.spent_or_more(condition))
                .unwrap_or_else(|| self.condition_after(condition, previous)),
        };
        let (condition, named_target) = match destroyed {
            Some((target, words)) => (words, Some((target, "its".to_owned()))),
            None => (
                condition,
                named_target.map(|(target, name)| (target, format!("{name}'s"))),
            ),
        };
        self.state_you |= state_you;
        let saved_it = self.this_is_it;
        self.this_is_it |= names_this;
        let saved_target = named_target.map(|target| self.named_condition_target.replace(target));
        let saved_do = std::mem::replace(&mut self.after_if_you_do, did);
        let mut clauses = self.effect(then);
        Self::those_also_gain(original, previous, then, &mut clauses);
        self.after_if_you_do = saved_do;
        if let Some(saved_target) = saved_target {
            self.named_condition_target = saved_target;
        }
        self.this_is_it = saved_it;
        if did
            && cast_trigger
            && let Effect::MayCast {
                player: Players::ThatPlayer,
                ..
            } = then
            && let Some(clause) = clauses.first_mut()
            && let Some(cast) = clause.strip_prefix("that player ")
        {
            *clause = format!("if the player does, they {cast}");
        } else if trailing && let [clause] = &mut clauses[..] {
            clause.push_str(" if ");
            clause.push_str(&conditionals::as_trailing(triggered_power, &condition));
        } else if after_payment && let Some(payment) = clauses.first_mut() {
            payment.push_str(" if ");
            payment.push_str(&condition);
        } else {
            let then = if say_then { "then " } else { "" };
            let also = if additional_tokens { "also " } else { "" };
            prefix(&mut clauses, &format!("{then}if {condition}, {also}"));
        }
        if let Some(otherwise) = otherwise {
            self.state_you = state_you;
            let mut more = self.effect(otherwise);
            prefix(&mut more, or_else);
            clauses.extend(more);
        }
        self.state_you = false;
        clauses
    }
}

/// "Sacrifice two Swamps. If you can't, ...": fewer were sacrificed than the instruction before
/// asked you for.
fn cant_sacrifice(condition: Condition, previous: Option<&Effect>) -> Option<String> {
    let (
        Condition::Compare(
            crate::Amount::Count(&Objects::Sacrificed),
            crate::Comparison::LessThan,
            asked,
        ),
        Some(&Effect::SacrificeChosen {
            player: Players::You,
            count,
            ..
        }),
    ) = (condition, previous)
    else {
        return None;
    };
    (asked == count).then(|| "you can't".to_owned())
}

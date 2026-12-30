//! Helpers of a conditional instruction: where its condition stands, and two conditions that a
//! card spells out as one branch.

use super::super::Ctx;
use crate::characteristics::Supertypes;
use crate::continuous::Modification;
use crate::effect::{
    Amount, Choose, Comparison, Condition, Effect, Objects, PaidAmount, Players, PutTo, Taken,
};
use crate::filter::{Filter, Stat, StatValue};

impl Ctx {
    /// "If A, x. If B, y.", where the card nests the two ([`independent_conditions`]).
    pub(super) fn two_conditions(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (first, second) = independent_conditions(condition, then, otherwise)?;
        let mut clauses = self.conditional(first.0, first.1, None, previous);
        clauses.extend(self.conditional(second.0, second.1, None, Some(first.1)));
        Some(clauses)
    }

    /// "You may reveal a creature card from among them and put it into your hand. If it's
    /// legendary, you gain 3 life. Put the rest on the bottom of your library in a random order.":
    /// what follows of the one card taken is said before the rest is put away.
    pub(super) fn taken_then_the_rest(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            look @ Effect::Dig {
                take:
                    Taken::Choose(Choose {
                        count: 1,
                        to: PutTo::Hand { reveal: true },
                        ..
                    }),
                top: 0,
                ..
            },
            Effect::If {
                condition: Condition::Is(Objects::Those, Filter::Supertypes(Supertypes::LEGENDARY)),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(look);
        let rest = clauses.pop()?;
        let mut more = self.effect(then);
        super::prefix(&mut more, "if it's legendary, ");
        clauses.extend(more);
        clauses.push(rest);
        Some(clauses)
    }
}

/// "Put a +1/+1 counter on that creature if its power is less than this creature's power":
/// the comparison of the triggered creature's power against this permanent's power trails the
/// counter placement, naming the creature as "its".
pub(super) fn power_of_triggered_on_counter(condition: Condition, then: &Effect) -> bool {
    matches!(
        condition,
        Condition::Compare(
            Amount::Power(Objects::TriggeredOn),
            Comparison::LessThan,
            Amount::Power(Objects::This),
        )
    ) && matches!(
        then,
        Effect::AddCounters {
            objects: Objects::TriggeredOn,
            ..
        }
    )
}

/// Writes `condition` as a trailing condition, turning an initial `"that creature's "` into
/// `"its "` when `triggered_power` is true.
pub(super) fn as_trailing(triggered_power: bool, condition: &str) -> String {
    if triggered_power && let Some(rest) = condition.strip_prefix("that creature's ") {
        return format!("its {rest}");
    }
    condition.to_owned()
}

/// Whether Oracle text says `condition` after the instruction it holds for: "You may play the
/// exiled card ... if a library has twenty or fewer cards in it.", and "Draw a card if it was
/// attacking. Otherwise, [this] deals 1 damage to each opponent."
pub(super) fn trails(condition: Condition, otherwise: Option<&Effect>) -> bool {
    if otherwise.is_some() {
        matches!(
            condition,
            Condition::Is(Objects::TriggeredOn, Filter::Attacking)
        )
    } else {
        matches!(
            condition,
            Condition::CastSpellOfColor(..)
                | Condition::Compare(_, _, Amount::NotedLifeTotal(_))
                | Condition::Compare(Amount::Fewest(..), ..)
                | Condition::ExploitedByThis
                | Condition::EnteredWithThisAbility
                | Condition::Compare(Amount::Power(Objects::This), Comparison::Equal, _)
        )
    }
}

/// "Target creature you control gets +2/+2 until end of turn if its power is 2": an exact
/// power asked of the creature the instruction changes is said after it, as "its".
pub(super) fn exact_power_of_changed(condition: Condition, then: &Effect) -> Option<String> {
    let Condition::Is(
        asked @ Objects::Target(_),
        Filter::Stat {
            stat: Stat::Power,
            cmp: Comparison::Equal,
            value: StatValue::Number(n),
        },
    ) = condition
    else {
        return None;
    };
    matches!(then, Effect::Modify { objects, .. } if *objects == asked)
        .then(|| format!("its power is {n}"))
}

/// "Gain control of target creature if its power is less than or equal to the number of
/// colors of mana spent to cast this spell": the check of the target the instruction takes
/// control of is said after it, as "its". The amount is left to the caller to word.
pub(super) fn power_within_colors(condition: Condition, then: &Effect) -> Option<Amount> {
    let Condition::Compare(
        Amount::Power(asked @ Objects::Target(_)),
        Comparison::AtMost,
        colors @ Amount::Paid(PaidAmount::ColorsSpent),
    ) = condition
    else {
        return None;
    };
    matches!(
        then,
        Effect::Modify {
            objects,
            modifications: [Modification::Control],
            ..
        } if *objects == asked
    )
    .then_some(colors)
}

/// Whether Oracle text says `condition` after the payment that `then` starts with: "you may pay
/// {W}{U}{B}{R}{G} if that player has 10 or less life. When you do, ..." A life total compared so
/// is of the player the trigger is about.
pub(super) fn trails_payment(condition: Condition, then: &Effect) -> bool {
    matches!(
        condition,
        Condition::Compare(Amount::Life(Players::ThatPlayer), ..)
    ) && matches!(then, Effect::Sequence([Effect::MayPay { .. }, ..]))
}

/// A condition and the instruction it holds for.
type Conditional<'a> = (Condition, &'a Effect);

/// Two conditions that are spelled out as every case of the pair, "if A { if B { x, y } else
/// { x } } else if B { y }", are "If A, x. If B, y." A card writes them so when doing `x` would
/// change what B reads.
fn independent_conditions<'a>(
    a: Condition,
    then: &'a Effect,
    otherwise: Option<&'a Effect>,
) -> Option<(Conditional<'a>, Conditional<'a>)> {
    let &Effect::If {
        condition: b,
        then: both,
        otherwise: Some(x_alone),
    } = then
    else {
        return None;
    };
    let Some(&Effect::If {
        condition: b_again,
        then: y_alone,
        otherwise: None,
    }) = otherwise
    else {
        return None;
    };
    let &Effect::Sequence([x, y]) = both else {
        return None;
    };
    // `Effect` has no equality, and two spellings of one instruction print alike.
    let alike = |left: &Effect, right: &Effect| format!("{left:?}") == format!("{right:?}");
    (b == b_again && a != b && alike(x, x_alone) && alike(y, y_alone))
        .then_some(((a, x_alone), (b, y_alone)))
}

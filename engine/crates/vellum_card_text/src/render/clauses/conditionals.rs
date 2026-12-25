//! Helpers of a conditional instruction: where its condition stands, and two conditions that a
//! card spells out as one branch.

use super::super::Ctx;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::filter::Filter;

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
                | Condition::Compare(Amount::Fewest(..), ..)
                | Condition::Compare(Amount::Power(Objects::This), Comparison::Equal, _)
        )
    }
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

//! An instruction whose condition is a player's choice or a permanent they may lack: "unless
//! you attacked this turn", "you lose 2 life unless you control a Villain", "each player who
//! doesn't loses 3 life".

use super::super::Ctx;
use super::subject_of;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};

/// The condition after "unless" where Oracle text says "[instruction] unless [condition]" for
/// an instruction done when `condition`, its negation, holds: "unless you attacked this turn",
/// and the life you lose "unless you control a Villain".
pub(super) fn unless(condition: Condition, then: &Effect) -> Option<&'static Condition> {
    let Condition::Not(inner) = condition else {
        return None;
    };
    // "Sacrifice this Aura unless a nonland permanent left the battlefield this turn or a spell
    // was warped this turn."
    if *inner == Condition::VOID && matches!(then, Effect::Sacrifice(Objects::This)) {
        return Some(inner);
    }
    match (inner, then) {
        (
            Condition::Compare(
                Amount::Tally(_, crate::Tally::AttackersDeclared, crate::Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            _,
        )
        | (
            Condition::Compare(
                Amount::Count(Objects::All { .. }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Effect::LoseLife {
                player: Players::You,
                ..
            },
        ) => Some(inner),
        _ => None,
    }
}

impl Ctx {
    /// "[Instruction] unless [condition]", where [`unless`] says so.
    pub(super) fn done_unless(
        &mut self,
        condition: Condition,
        then: &Effect,
    ) -> Option<Vec<String>> {
        let unless = self.condition(*unless(condition, then)?);
        let mut clauses = self.effect(then);
        match clauses.first_mut() {
            Some(first) => {
                first.push_str(" unless ");
                first.push_str(&unless);
            }
            None => clauses.push(format!("unless {unless}")),
        }
        Some(clauses)
    }

    /// "Each player may discard a card. Each player who doesn't loses 3 life": what each of a
    /// group of players does, or has happen to them, by whether they did what the instruction
    /// before offered.
    pub(super) fn each_player_who(
        &mut self,
        condition: Condition,
        then: &Effect,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let group = self.group?;
        if subject_of(then) != Some(Players::ThatPlayer) {
            return None;
        }
        let chose = if condition == Condition::Did {
            "does"
        } else if condition == Condition::Not(&Condition::Did) {
            // A discard is not offered, so a player who didn't was unable to.
            if matches!(previous, Some(Effect::Discard { .. })) {
                "can't"
            } else {
                "doesn't"
            }
        } else {
            return None;
        };
        let who = self.player(group);
        let mut clauses = self.effect(then);
        let first = clauses.first_mut()?;
        if let Some(rest) = first.strip_prefix(&who) {
            *first = format!("{who} who {chose}{rest}");
        }
        Some(clauses)
    }
}

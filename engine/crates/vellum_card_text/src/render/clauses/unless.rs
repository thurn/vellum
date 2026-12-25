//! An instruction whose condition is a player's choice or a permanent they may lack: "unless
//! you attacked this turn", "you lose 2 life unless you control a Villain", "each player who
//! doesn't loses 3 life".

use super::super::Ctx;
use super::super::filters::Kind;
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
    // "Discard a card unless a permanent entered the battlefield face down under your control
    // this turn or you turned a permanent face up this turn."
    if matches!(inner, Condition::FaceDownPlay(_)) {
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
    /// A conditional instruction that Oracle text says with "unless" or by who did not.
    pub(super) fn unless_forms(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        if otherwise.is_some() {
            return self
                .tapped_before_return(condition, then, otherwise)
                .or_else(|| self.unless_instead(condition, then, otherwise))
                .or_else(|| self.created_if_none(condition, then, otherwise));
        }
        self.done_unless(condition, then, previous)
            .or_else(|| self.each_player_who(condition, then, previous))
    }

    /// "[Instruction] unless [condition]", where [`unless`] says so, or where the negated
    /// condition has no words of its own: "Then discard a card unless there are seven or more
    /// cards in your graveyard."
    fn done_unless(
        &mut self,
        condition: Condition,
        then: &Effect,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let mut after_draw = false;
        let inner = if let Some(inner) = unless(condition, then) {
            inner
        } else {
            let Condition::Not(inner) = condition else {
                return None;
            };
            let mentioned = self.mentioned.clone();
            let negated = self.condition(condition);
            self.mentioned = mentioned;
            if !negated.starts_with("it's not true that ") {
                return None;
            }
            after_draw = matches!(previous, Some(Effect::Draw { .. }))
                && matches!(then, Effect::Discard { .. });
            inner
        };
        let unless = self.condition(*inner);
        let mut clauses = self.effect(then);
        if after_draw && let Some(first) = clauses.first_mut() {
            first.insert_str(0, "then ");
        }
        match clauses.first_mut() {
            Some(first) => {
                first.push_str(" unless ");
                first.push_str(&unless);
            }
            None => clauses.push(format!("unless {unless}")),
        }
        Some(clauses)
    }

    /// "Counter target spell unless its controller pays {2}. If [condition], counter that
    /// spell unless its controller pays {4} instead.": one counter whose price depends on the
    /// condition.
    fn unless_instead(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            &Effect::Unless {
                effect: &Effect::Counter(Objects::Target(dearer)),
                player,
                ..
            },
            Some(
                instruction @ &Effect::Unless {
                    effect: &Effect::Counter(Objects::Target(cheaper)),
                    player: same,
                    ..
                },
            ),
        ) = (then, otherwise)
        else {
            return None;
        };
        if dearer != cheaper || player != same {
            return None;
        }
        let mut clauses = self.effect(instruction);
        let condition = self.condition(condition);
        let mut alternative = self.effect(then);
        let first = alternative.first_mut()?;
        *first = format!(
            "if {condition}, {}",
            first.replacen("counter it ", "counter that spell ", 1)
        );
        alternative.last_mut()?.push_str(" instead");
        clauses.extend(alternative);
        Some(clauses)
    }

    /// "Create a 1/1 black Snail creature token if you don't control a Snail. Otherwise, put
    /// a +1/+1 counter on a Snail you control.": the condition follows the token.
    fn created_if_none(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Not(_),
            Effect::CreateTokens { .. },
            Some(&Effect::Sequence(
                &[
                    Effect::Choose { among, .. },
                    Effect::AddCounters {
                        objects: Objects::Those,
                        kind,
                        count: Amount::Fixed(1),
                    },
                ],
            )),
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        let Objects::All { filter, .. } = among else {
            return None;
        };
        let mut clauses = self.effect(then);
        let condition = self.condition(condition);
        let last = clauses.last_mut()?;
        last.push_str(" if ");
        last.push_str(&condition);
        let one = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        clauses.push(format!("otherwise, put a {} counter on {one}", kind.name()));
        Some(clauses)
    }

    /// "Each player may discard a card. Each player who doesn't loses 3 life": what each of a
    /// group of players does, or has happen to them, by whether they did what the instruction
    /// before offered.
    fn each_player_who(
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

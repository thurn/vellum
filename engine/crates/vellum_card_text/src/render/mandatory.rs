//! Instructions that Oracle text states as an order with a way out: "pay {E}{E}. If you can't,
//! ...", and "If it's a permanent card, you may ... Otherwise, you may ...".

use super::Ctx;
use super::filters::Kind;
use super::words::capitalized;
use crate::cost::CostPart;
use crate::counter::CounterKind;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players, PutOnto};
use crate::effect::{Attacking, Defenders};
use vellum_card::CounterEffect;

impl Ctx {
    /// "Pay {E}{E}. If you can't, return this creature to its owner's hand and you get {E}":
    /// the counters are removed when there are enough to pay all of them, and the player may
    /// not decline (see CR 107.14 and CR 118.3).
    pub(super) fn pay_or_else(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Compare(
            Amount::PlayerCounters(Players::You, CounterKind::Energy),
            Comparison::AtLeast,
            Amount::Fixed(needed),
        ) = condition
        else {
            return None;
        };
        let Effect::Counters(CounterEffect::RemovePlayerCounters {
            player: Players::You,
            kind: Some(CounterKind::Energy),
            count: Amount::Fixed(paid),
            up_to: false,
        }) = *then
        else {
            return None;
        };
        if paid != needed {
            return None;
        }
        let mut clauses = vec![format!(
            "pay {}",
            super::costs::own_counters_paid(&CostPart::PayCounters(CounterKind::Energy, paid))?
        )];
        // One sentence of what failing does: "return ... and you get {E}".
        let failed = self.effect(otherwise?).join(" and ");
        clauses.push(format!("if you can't, {failed}"));
        Some(clauses)
    }

    /// "Assimilate a creature card exiled with it. If you can't, exile up to one target
    /// creature": one of some objects is chosen and acted on when there is one, and something else
    /// happens when there is none.
    pub(super) fn assimilate_or_else(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Compare(Amount::Count(&counted), Comparison::AtLeast, Amount::Fixed(1)) =
            condition
        else {
            return None;
        };
        let Effect::Sequence(
            &[
                Effect::Choose {
                    player: Players::You,
                    among: among @ Objects::Matching(&Objects::ExiledWithThis, filter),
                    optional: false,
                    ..
                },
                Effect::Assimilate(Objects::Those),
            ],
        ) = *then
        else {
            return None;
        };
        if among != counted {
            return None;
        }
        let card = self
            .noun(filter, Kind::Card(None))
            .indefinite(Kind::Card(None));
        let mut clauses = vec![format!("assimilate {card} exiled with it")];
        let mut failed = self.effect(otherwise?);
        super::clauses::prefix(&mut failed, "if you can't, ");
        clauses.extend(failed);
        Some(clauses)
    }

    /// "Otherwise, you may put it on the bottom of your library": the offer after "if it's a
    /// permanent card, you may put it onto the battlefield", which also stands when that offer
    /// was declined.
    pub(super) fn otherwise_may(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Option<Vec<String>> {
        if condition != Condition::Not(&Condition::Did)
            || otherwise.is_some()
            || !matches!(
                *then,
                Effect::May {
                    effect: &Effect::PutIntoLibrary {
                        objects: Objects::LibraryTop {
                            players: &Players::You,
                            count: &Amount::Fixed(1),
                        },
                        ..
                    },
                    ..
                }
            )
            || !matches!(
                previous,
                Some(Effect::If {
                    condition: Condition::Is(Objects::Those, _),
                    ..
                })
            )
            || self.put_of_revealed_top().is_none()
        {
            return None;
        }
        let mut clauses = self.effect(then);
        // The card just revealed is still "it".
        if let Some(first) = clauses.first_mut() {
            *first = first.replace(
                "the top card of your library on the bottom of its owner's library",
                "it on the bottom of your library",
            );
        }
        super::clauses::prefix(&mut clauses, "otherwise, ");
        Some(clauses)
    }

    /// "You may put it onto the battlefield": the card revealed from the top of a library was
    /// never on the battlefield, so it is not returned there.
    pub(super) fn puts_revealed_top(&mut self, onto: &PutOnto, tapped: &str) -> Option<String> {
        if self.put_of_revealed_top() != Some(onto) {
            return None;
        }
        // "... onto the battlefield with a manifestation counter on it", and what the
        // permanent enters changed to.
        let counters = self.with_counters(onto, false);
        let whom = match onto.attacking {
            Some(Attacking::Players(Defenders::DefendingPlayer)) => {
                " defending player or a planeswalker they control"
            }
            _ => "",
        };
        let clause = self.clause(Players::You, ("put", "puts"), |_| {
            format!("it onto the battlefield{tapped}{whom}{counters}")
        });
        Some(match self.changed_as_entering(onto.changed, false) {
            Some(changed) => format!("{clause}. {}", capitalized(&changed)),
            None => clause,
        })
    }

    /// The card a "reveal the top card of your library. If it's ..., [you may] put it onto the
    /// battlefield" ability puts there: what the reveal and the immediately following `if` say,
    /// so that "it" is the one card revealed.
    fn put_of_revealed_top(&self) -> Option<&'static PutOnto> {
        let crate::Behavior::Data(&crate::Effect::Sequence(effects)) = self.ability?.body() else {
            return None;
        };
        let put = effects.windows(2).find_map(|pair| match pair {
            [
                crate::Effect::Reveal(Objects::LibraryTop {
                    players: Players::You,
                    count: crate::Amount::Fixed(1),
                }),
                crate::Effect::If {
                    condition: crate::Condition::Is(Objects::Those, _),
                    then:
                        crate::Effect::May {
                            effect: crate::Effect::PutOntoBattlefield(put),
                            ..
                        }
                        | crate::Effect::PutOntoBattlefield(put),
                    ..
                },
            ] => Some(*put),
            _ => None,
        })?;
        (put.objects == Objects::Those
            && put.under.is_none()
            && !put.linked
            && put.attacking_if.is_none()
            && put.counters_if.is_none())
        .then_some(put)
    }
}

//! Blight among the parts of a cost (see CR 701.68), and its reminder text.

use crate::cost::{Chosen, CostAction, CostPart};
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::words::number;
use crate::{Ability, CounterKind, Face, Governed};

impl Ctx {
    /// "Blight X", or "put X +1/+1 counters on a creature you control"
    /// ([`CostAction::PutXCounters`]).
    pub(super) fn put_x_counters(&mut self, kind: CounterKind, chosen: Chosen) -> Option<String> {
        if chosen == blight_chosen() && kind == CounterKind::MinusOne {
            return Some("blight X".to_owned());
        }
        let things = self.chosen_things(chosen, Kind::Permanent)?;
        Some(format!(
            "put X {} counters on {things} you control",
            kind.name()
        ))
    }

    /// What follows "blight X" on its line: " X can't be greater than the greatest toughness among
    /// creatures you control.", or nothing where the face has no such cost or limit.
    pub(in crate::render) fn blight_limit(&mut self, face: &Face) -> String {
        match face.max_x() {
            Some(max) if blights_x(face) => {
                format!(" X can't be greater than {}.", self.amount(*max))
            }
            _ => String::new(),
        }
    }
}

fn blights_x(face: &Face) -> bool {
    face.additional_cost.iter().any(CostPart::puts_x_counters)
}

/// Whether the line of the face's "blight X" says `ability`, the limit on that X
/// ([`Ctx::blight_limit`]).
pub(in crate::render) fn says_blight_limit(face: &Face, ability: &Ability) -> bool {
    blights_x(face)
        && (ability.rule()).is_some_and(|rule| matches!(rule.what, Governed::SpellXAtMost(_)))
}

/// The objects blight chooses: one creature its payer controls (CR 701.68a).
pub(super) fn blight_chosen() -> Chosen {
    match CostPart::blight(1) {
        CostPart::Chosen(_, chosen) => chosen,
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::ManaForEach(..)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. } => unreachable!("blight chooses a creature"),
    }
}

/// Blight's reminder text, for a cost with a blight part among its parts or their alternatives:
/// "(To blight 2, put two -1/-1 counters on a creature you control.)", and for blight X "(Put X -1/-1
/// counters on a creature you control.)".
pub(in crate::render) fn blight_reminder(parts: &[CostPart]) -> Option<String> {
    parts.iter().find_map(|part| match part {
        CostPart::Chosen(CostAction::PutCounters(CounterKind::MinusOne, n), chosen)
            if *chosen == blight_chosen() =>
        {
            let counters = if *n == 1 {
                "a -1/-1 counter".to_owned()
            } else {
                format!("{} -1/-1 counters", number(*n))
            };
            Some(format!(
                "(To blight {n}, put {counters} on a creature you control.)"
            ))
        }
        CostPart::Chosen(CostAction::PutXCounters(CounterKind::MinusOne), chosen)
            if *chosen == blight_chosen() =>
        {
            Some("(Put X -1/-1 counters on a creature you control.)".to_owned())
        }
        CostPart::OneOf(costs) => costs.iter().find_map(|c| blight_reminder(c.parts())),
        CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::ManaForEach(..)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_)
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. } => None,
    })
}

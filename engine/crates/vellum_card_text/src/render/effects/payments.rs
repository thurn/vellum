//! The payments an effect offers as it resolves: "you may pay [cost]", "any amount of {E}" and
//! "any amount of life".

use super::Ctx;
use crate::{CounterKind, Players};

impl Ctx {
    /// "You may pay any amount of {E}", or "any number of [kind] counters".
    pub(super) fn pay_any_counters(&mut self, player: Players, kind: CounterKind) -> Vec<String> {
        self.may = true;
        let (paid, counted) = if kind == CounterKind::Energy {
            (
                "any amount of {E}".to_owned(),
                "the amount of {E}".to_owned(),
            )
        } else {
            let name = kind.name();
            (
                format!("any number of {name} counters"),
                format!("the number of {name} counters"),
            )
        };
        self.paid_this_way = Some(format!("{counted} paid this way"));
        vec![self.clause(player, ("pay", "pays"), |_| paid)]
    }

    /// "You may pay any amount of life."
    pub(super) fn pay_any_life(&mut self, player: Players) -> Vec<String> {
        self.may = true;
        vec![self.clause(player, ("pay", "pays"), |_| "any amount of life".to_owned())]
    }

    /// "You may pay {G} up to three times."
    pub(super) fn pay_up_to(
        &mut self,
        player: Players,
        cost: crate::ManaCost,
        most: u8,
    ) -> Vec<String> {
        self.may = true;
        let cost = crate::render::words::mana_text(cost);
        let times = if most == 1 {
            "once".to_owned()
        } else {
            format!("{} times", crate::render::words::number(most))
        };
        vec![self.clause(player, ("pay", "pays"), |_| format!("{cost} up to {times}"))]
    }

    /// "You may pay {1}{W} any number of times."
    pub(super) fn pay_any_times(&mut self, player: Players, cost: crate::ManaCost) -> Vec<String> {
        self.may = true;
        let cost = crate::render::words::mana_text(cost);
        vec![self.clause(player, ("pay", "pays"), |_| {
            format!("{cost} any number of times")
        })]
    }

    /// "You may pay {E}{E}", and the like.
    pub(super) fn offered_payment(&mut self, player: Players, cost: crate::Cost) -> Vec<String> {
        self.paid_x |= cost.mana.x > 0;
        self.may_pay(player, cost)
    }
}

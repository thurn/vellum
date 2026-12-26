//! Wording for a comparison that asks what the instruction before did, or how far a life total
//! is above the starting one.

use crate::{Amount, Comparison, Objects, Players};

use super::super::filters::Kind;
use super::Ctx;

impl Ctx {
    pub(super) fn compare_this_way(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        if comparison != Comparison::AtLeast {
            return None;
        }
        match (left, right) {
            (Amount::OTHER_SPELLS_CAST, Amount::Fixed(1)) => {
                Some("you've cast another spell this turn".to_owned())
            }
            // "If you sacrificed a permanent this way".
            (Amount::ThoseOf(Players::You), Amount::Fixed(1)) if self.sacrificed.is_some() => {
                Some("you sacrificed a permanent this way".to_owned())
            }
            // "If at least one creature card was exiled this way".
            (Amount::Count(&Objects::Matching(&Objects::Those, filter)), Amount::Fixed(1))
                if self.done_this_way == Some("exiled") =>
            {
                let kind = Kind::Card(None);
                let card = self.noun(filter, kind).singular(kind);
                Some(format!("at least one {card} was exiled this way"))
            }
            (Amount::Life(Players::You), Amount::NotedLifeTotal(objects)) => Some(format!(
                "your life total is greater than or equal to the last noted life total for {}",
                self.objects(objects)
            )),
            // "If you have at least 10 life more than your starting life total".
            (Amount::Life(Players::You), Amount::Plus(n, &Amount::StartingLife(Players::You))) => {
                Some(format!(
                    "you have at least {n} life more than your starting life total"
                ))
            }
            _ => None,
        }
    }
}

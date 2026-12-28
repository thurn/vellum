//! "As this creature is turned face up, put four +1/+1 counters on it.", alone or as the second
//! half of "enters or is turned face up".

use super::super::Ctx;
use crate::ability::Ability;
use crate::continuous::{Replaced, Rewrite};
use crate::counter::CounterKind;
use crate::effect::Amount;
use crate::index::ExceptIx;

impl Ctx {
    /// "As this creature is turned face up, it becomes your choice of 5/1 or 1/5".
    pub(super) fn turned_up_as_form(&self, this: &str, forms: &[ExceptIx]) -> String {
        format!(
            "as {this} is turned face up, {}",
            self.becomes_form_list(forms)
        )
    }

    /// "As this creature enters or is turned face up, it becomes your choice of 5/1 or 1/5.":
    /// two replacements of one paragraph that offer the same forms.
    pub(in crate::render) fn enters_or_turned_up_as_form(
        &self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let (enters, turned) = (before.replacement()?, ability.replacement()?);
        let Rewrite::EntersAsForm(forms) = turned.rewrite else {
            return None;
        };
        if enters.replaces != Replaced::ThisEnters
            || turned.replaces != Replaced::ThisTurnedFaceUp
            || enters.rewrite != turned.rewrite
            || before.condition().is_some()
            || ability.condition().is_some()
        {
            return None;
        }
        let text = format!(
            "as {} enters or is turned face up, {}",
            self.this,
            self.becomes_form_list(forms)
        );
        Some(super::super::abilities::sentences(&[text]))
    }

    /// "As this creature is turned face up, put four +1/+1 counters on it".
    pub(super) fn turned_up_with_counters(
        &mut self,
        this: &str,
        kind: CounterKind,
        n: Amount,
    ) -> String {
        format!(
            "as {this} is turned face up, {}",
            self.puts_counters(kind, n)
        )
    }

    /// "As this creature enters or is turned face up, put X +1/+1 counters on it, where X is the
    /// number of other creatures you control.": two replacements of one paragraph that put the
    /// same counters.
    pub(in crate::render) fn enters_or_turned_up_with_counters(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let (enters, turned) = (before.replacement()?, ability.replacement()?);
        let Rewrite::EntersWithCounters(kind, n) = turned.rewrite else {
            return None;
        };
        if enters.replaces != Replaced::ThisEnters
            || turned.replaces != Replaced::ThisTurnedFaceUp
            || enters.rewrite != turned.rewrite
            || before.condition().is_some()
            || ability.condition().is_some()
        {
            return None;
        }
        let this = self.this.clone();
        let text = format!(
            "as {this} enters or is turned face up, {}",
            self.puts_counters(kind, *n)
        );
        Some(super::super::abilities::sentences(&[text]))
    }

    /// "Put four +1/+1 counters on it", or "put X +1/+1 counters on it, where X is the number of
    /// other creatures you control".
    fn puts_counters(&mut self, kind: CounterKind, n: Amount) -> String {
        let singular = format!("{} counter", kind.name());
        if let Amount::Count(_) = n {
            // The sentence names X here, so the amount is written out.
            let outer = std::mem::replace(&mut self.where_x, false);
            let amount = self.amount(n);
            self.where_x = outer;
            return format!("put X {singular}s on it, where X is {amount}");
        }
        let counters = self.count_of(n, &singular, &format!("{singular}s"));
        format!("put {counters} on it")
    }
}

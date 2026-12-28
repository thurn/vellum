//! "Exchange control of two target creatures."

use super::super::Ctx;
use super::super::words::plural;
use crate::effect::Objects;

impl Ctx {
    /// "Its controller chooses target permanent another player controls that shares a card type
    /// with it. Exchange control of those permanents." ([`crate::TargetSpec::others_chosen_by_that_player`]),
    /// where `second` is that target.
    pub(in crate::render) fn exchange_with_chosen(
        &mut self,
        second: Objects,
    ) -> Option<Vec<String>> {
        let [spec] = self.targets else {
            return None;
        };
        if !matches!(second, Objects::Target(_))
            || spec.chosen_by_carried != Some(crate::CarriedChoice::OpponentsControl)
        {
            return None;
        }
        let target = self.objects(second);
        let (noun, quality) = target.split_once(" that ").unwrap_or((&target, ""));
        let quality = if quality.is_empty() {
            String::new()
        } else {
            format!(" that {quality}")
        };
        Some(vec![
            format!("its controller chooses {noun} another player controls{quality}"),
            "exchange control of those permanents".to_owned(),
        ])
    }

    /// "Exchange control of [one] and [the other]" (CR 701.12b). Two targets of one kind, the
    /// second of which only has to differ from the first, are "two target creatures".
    pub(in crate::render) fn exchange_control(
        &mut self,
        first: Objects,
        second: Objects,
    ) -> String {
        // One operand twice names both permanents: "two target permanents".
        if first == second {
            return format!("exchange control of {}", self.objects(first));
        }
        let (first, second) = (self.objects(first), self.objects(second));
        if let Some(noun) = first.strip_prefix("target ")
            && !noun.contains(' ')
            && second.strip_prefix("another ") == Some(first.as_str())
        {
            return format!("exchange control of two target {}", plural(noun));
        }
        // "Two target [permanents] that share a card type".
        if let Some(noun) = first.strip_prefix("target ")
            && (second.strip_prefix("another "))
                .and_then(|second| second.strip_suffix(" that shares a card type with it"))
                == Some(first.as_str())
        {
            let both = plural(noun);
            return format!("exchange control of two target {both} that share a card type");
        }
        format!("exchange control of {first} and {second}")
    }
}

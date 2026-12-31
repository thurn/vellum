//! Preventing all the damage of sources that a filter accepts, with none chosen.

use super::{Ctx, Filter, Kind, Objects, Players, Recipients, asks_for_creatures};
use crate::ChosenKind;

impl Ctx {
    /// "Prevent all damage that red sources would deal to creatures you control this turn"
    /// ([`crate::Prevention::AllFromAnySource`]).
    pub(super) fn prevention_from_sources(
        &mut self,
        to: Recipients,
        subject: String,
        from: Option<&'static Filter>,
        damage: &str,
    ) -> String {
        let to_everything = to.are_everything();
        let recipients = to;
        let to = if let Recipients::Permanents(Objects::All { filter, .. }) = to {
            self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
        } else {
            subject
        };
        let sources = from.map_or_else(|| "sources".to_owned(), |from| self.shielded_from(*from));
        if to_everything && from == Some(&Filter::Chosen(ChosenKind::Color)) {
            return format!("prevent all {damage} that {sources} would deal this turn");
        }
        if to_everything {
            return format!("prevent all {damage} that would be dealt this turn by {sources}");
        }
        // "Dealt to that creature this turn by colorless sources" of one target.
        if let Recipients::Permanents(Objects::Target(n))
        | Recipients::Both(Players::Target(_), Objects::Target(n)) = recipients
        {
            let to = match self.targets.get(n.index()) {
                Some(spec) if to == "it" => self.noun(spec.filter, Kind::Permanent).that_one_of(),
                _ => to,
            };
            return format!(
                "prevent all {damage} that would be dealt to {to} this turn by {sources}"
            );
        }
        // Oracle text names whose the sources are after what would be dealt the damage: "to you and
        // planeswalkers you control this turn by sources you don't control".
        if from == Some(&Filter::Not(&Filter::Whose(&Players::You))) {
            let to = if let Recipients::Both(Players::You, Objects::All { filter, .. }) = recipients
            {
                let yours = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("you and {yours}")
            } else {
                to
            };
            return format!(
                "prevent all {damage} that would be dealt to {to} this turn by {sources}"
            );
        }
        // "Dealt to you this turn by creatures with flying": creatures are read as the damage
        // would be dealt, and Oracle text names them last.
        if let Some(&from) = from
            && asks_for_creatures(from)
        {
            let sources = self.damage_sources(from);
            return format!(
                "prevent all {damage} that would be dealt to {to} this turn by {sources}"
            );
        }
        format!("prevent all {damage} that {sources} would deal to {to} this turn")
    }
}

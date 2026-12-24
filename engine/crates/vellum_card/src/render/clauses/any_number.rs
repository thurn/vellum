//! Clauses written from a choice of any number of objects ([`Effect::ChooseCards`] with `up_to`)
//! and what is done with them: "you may sacrifice any number of other creatures", "you may attach
//! any number of Equipment you control to target creature you control" and "you may remove a lore
//! counter from each of any number of Sagas you control".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::{Amount, Effect, Objects, Players};

/// What an ability's choice of any number of objects ([`Effect::ChooseCards`] with `up_to`) picks
/// among, for its prompt: "other creatures", "Equipment", "Sagas". The player who controls them is
/// left out, since the prompt offers no others. `None` for an ability with no such choice.
pub fn render_any_number(ability: &crate::Ability, words: &crate::Words) -> Option<String> {
    let among = ability.any_number_of()?;
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(ability.kind())
    };
    Some(ctx.several(among, true))
}

impl Ctx {
    /// The choice of any number of objects and the instruction that acts on them, as one clause.
    /// Choosing none is declining, so Oracle text says "you may".
    pub(super) fn any_number_and(&mut self, choose: &Effect, act: &Effect) -> Option<String> {
        let Effect::ChooseCards {
            player,
            among,
            count: Amount::Fixed(u8::MAX),
            up_to: true,
            ..
        } = *choose
        else {
            return None;
        };
        #[allow(
            clippy::wildcard_enum_match_arm,
            reason = "every other instruction stands alone"
        )]
        let (verb, before, after): (_, String, String) = match *act {
            Effect::Sacrifice(Objects::Those) => {
                (("sacrifice", "sacrifices"), String::new(), String::new())
            }
            // "Return any number of creatures that saddled it this turn to their owner's hand."
            Effect::ReturnToHand(Objects::Those) => (
                ("return", "returns"),
                String::new(),
                " to their owner's hand".to_owned(),
            ),
            Effect::Attach {
                objects: Objects::Those,
                to,
            } => {
                let host = self.attach_host(to);
                (("attach", "attaches"), String::new(), format!(" to {host}"))
            }
            Effect::RemoveCounters {
                objects: Objects::Those,
                kind: Some(kind),
                count,
                up_to: false,
            } => {
                let name = kind.name();
                let counters = self.count_of(
                    count,
                    &format!("{name} counter"),
                    &format!("{name} counters"),
                );
                (
                    ("remove", "removes"),
                    format!("{counters} from each of "),
                    String::new(),
                )
            }
            _ => return None,
        };
        // A player sacrifices only what they control (see CR 701.21a), which goes unsaid.
        let unsaid = matches!(act, Effect::Sacrifice(_));
        self.may = true;
        self.plural = true;
        Some(self.clause(player, verb, |c| {
            let said = c.several(among, unsaid);
            format!("{before}any number of {said}{after}")
        }))
    }

    /// The objects of `among` in the plural, for a choice of any number of them: "other creatures you
    /// control", or with `unsaid` "other creatures".
    pub(in crate::render) fn several(&mut self, among: Objects, unsaid: bool) -> String {
        let among = if let Objects::Other(&Objects::All { zone, filter }) = among {
            let kind = Kind::of_zone(zone);
            format!("other {}", self.noun(filter, kind).plural(kind))
        } else {
            self.objects(among)
        };
        let said = among.strip_prefix("all ").unwrap_or(&among);
        if unsaid {
            said.strip_suffix(" you control").unwrap_or(said).to_owned()
        } else {
            said.to_owned()
        }
    }

    /// [`Ctx::any_number_and`] of a removal of counters, then "put a +1/+1 counter on this creature
    /// for each lore counter removed this way".
    pub(super) fn any_number_of_counters(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            choose,
            remove @ Effect::RemoveCounters {
                kind: Some(removed),
                ..
            },
            Effect::AddCounters {
                objects,
                kind,
                count: Amount::ThatMany,
            },
        ] = effects
        else {
            return None;
        };
        let first = self.any_number_and(choose, remove)?;
        self.may = false;
        let onto = self.objects(*objects);
        let (put, removed) = (kind.name(), removed.name());
        let second = self.clause(Players::You, ("put", "puts"), |_| {
            format!(
                "{} on {onto} for each {removed} counter removed this way",
                super::super::words::with_article(&format!("{put} counter"))
            )
        });
        Some(vec![first, second])
    }
}

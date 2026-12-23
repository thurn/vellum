//! Attaching an Equipment picked as the instruction is reached, said as one instruction.

use super::Ctx;
use super::filters::Kind;
use crate::Subtype;
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::trigger::Subject;

impl Ctx {
    /// Whether `subject` is an Equipment, as "Whenever a nontoken Equipment you control
    /// enters" says: an Equipment is no "that creature".
    pub(super) fn names_equipment(&self, subject: Subject) -> bool {
        matches!(
            subject,
            Subject::A(Filter::All([Filter::SubtypeWord(word), ..]))
                if word.read(&self.words) == Subtype::Equipment
        )
    }

    /// "Attach an Equipment that was attached to Zack Fair to that creature", a pick and the
    /// attach of what it took; and "you may attach one of them to a Samurai you control", an
    /// optional pick of what was carried, then a pick of its host for each one taken. `None`
    /// for any other pair.
    pub(super) fn chosen_attach(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let &Effect::Choose {
            among,
            optional,
            hidden: false,
            ..
        } = effect
        else {
            return None;
        };
        match (among, *next) {
            (
                Objects::WasAttachedToThis(_),
                Effect::Attach {
                    objects: Objects::Those,
                    to,
                },
            ) if !optional => {
                let equipment = self.objects(among);
                Some(format!("attach {equipment} to {}", self.objects(to)))
            }
            (
                Objects::Matching(&Objects::Carried, _),
                Effect::ForEachObject {
                    objects: Objects::Those,
                    effect:
                        &Effect::Sequence(
                            &[
                                Effect::Choose {
                                    among:
                                        Objects::Matching(
                                            &Objects::All {
                                                filter: Filter::Whose(&Players::You),
                                                ..
                                            },
                                            host,
                                        ),
                                    ..
                                },
                                Effect::Attach {
                                    objects: Objects::Each,
                                    to: Objects::Those,
                                },
                            ],
                        ),
                },
            ) if optional => {
                let kind = Kind::Permanent;
                let host = self.noun(host, kind).indefinite(kind);
                Some(format!("you may attach one of them to {host} you control"))
            }
            _ => None,
        }
    }
}

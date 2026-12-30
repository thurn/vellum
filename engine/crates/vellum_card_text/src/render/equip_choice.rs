//! Attaching an Equipment picked as the instruction is reached, said as one instruction.

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::trigger::Subject;
use crate::{Subtype, Zone};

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

    /// "Sacrifice this permanent and attach Nettlevine Blight to a creature or land you control":
    /// of an ability an Aura grants, whose next host is chosen as the ability resolves.
    pub(super) fn sacrificed_and_attached(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            sacrifice @ Effect::Sacrifice(Objects::This),
            Effect::Choose {
                player: Players::You,
                among: Objects::All { filter, .. },
                optional: false,
                ..
            },
            Effect::Attach {
                objects: aura @ Objects::Granter,
                to: Objects::Those,
            },
        ] = effects
        else {
            return None;
        };
        let sacrifice = self.effect(sacrifice).join(" ");
        let aura = self.objects(*aura);
        let kind = Kind::Permanent;
        let host = self.noun(*filter, kind).indefinite(kind);
        Some(format!("{sacrifice} and attach {aura} to {host}"))
    }

    /// "Attach an Equipment that was attached to Zack Fair to that creature", a pick and the
    /// attach of what it took; and "you may attach one of them to a Samurai you control", an
    /// optional pick of what was carried, then a pick of its host for each one taken; and "you
    /// may attach it to a creature you control", an optional host for the one a "for each" is on.
    /// `None` for any other pair.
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
            (
                Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                },
                Effect::Attach {
                    objects: objects @ Objects::Each,
                    to: Objects::Those,
                },
            ) if optional => {
                let kind = Kind::Permanent;
                let attached = self.objects(objects);
                let host = self.noun(filter, kind).indefinite(kind);
                Some(format!("you may attach {attached} to {host}"))
            }
            _ => None,
        }
    }
}

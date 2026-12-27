//! What an Aura says of its host once it is a creature: a Vehicle the Aura crews into one, and
//! an artifact that becomes a creature of a fixed size.

use super::{Attached, Ctx};
use crate::Types;
use crate::ability::Ability;
use crate::characteristics::Subtype;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::{Amount, Condition, Objects};
use crate::filter::Filter;
use crate::trigger::{Subject, Trigger};

impl Ctx {
    /// "When enchanted artifact is put into a graveyard": an Aura's permanent that need not be
    /// a creature (see CR 700.4). A land that the Aura itself makes a creature "dies",
    /// while Tezzeret's Touch still says its artifact is put into a graveyard.
    pub(super) fn host_is_put_into_graveyard(&self, trigger: &Trigger) -> bool {
        matches!(trigger.subject, Subject::AttachedTo)
            && matches!(
                self.attached,
                Attached::Aura {
                    noun: "artifact" | "enchantment" | "land",
                    ..
                }
            )
            && !(matches!(self.attached, Attached::Aura { noun: "land", .. })
                && self.host_is_made_a_creature())
    }

    /// Whether a static ability of the card always makes what it is attached to a creature.
    fn host_is_made_a_creature(&self) -> bool {
        self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| {
                ability.layer().is_some_and(|layer| {
                    layer.affected == Objects::AttachedTo
                        && layer.condition.is_none()
                        && (layer.modifications).contains(&Modification::AddTypes(Types::CREATURE))
                })
            })
        })
    }

    /// "Enchanted creature gets +2/+2 and has flying": the bonus of an Aura whose other ability
    /// makes an enchanted Vehicle a creature, so that the host of the bonus is always one (see
    /// CR 613.1d). `text` is the ability's effect without its condition.
    pub(super) fn said_of_crewed_vehicle(
        &self,
        ability: &Ability,
        condition: Condition,
        text: &str,
    ) -> Option<String> {
        let host = Objects::AttachedTo;
        let is_creature = Condition::Is(host, Filter::Types(Types::CREATURE));
        let is_vehicle = Condition::Is(host, Filter::Subtype(Subtype::Vehicle));
        if condition != is_creature || ability.layer()?.affected != host {
            return None;
        }
        let crews = self.face?.abilities.iter().any(|other| {
            other.layer().is_some_and(|layer| {
                layer.affected == host
                    && layer.condition == Some(is_vehicle)
                    && layer.modifications == [Modification::AddTypes(Types::CREATURE)]
            })
        });
        let rest = text.strip_prefix(&self.attached_to())?;
        crews.then(|| format!("enchanted creature{rest}"))
    }

    /// "Enchanted artifact is a Golem creature with base power and toughness 5/4 in addition to
    /// its other types".
    pub(super) fn host_becomes_creature(&mut self, layer: &LayerSpec) -> Option<String> {
        if !matches!(self.attached, Attached::Aura { .. }) || layer.affected != Objects::AttachedTo
        {
            return None;
        }
        let [
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(power), &Amount::Fixed(toughness)),
            ref rest @ ..,
        ] = *layer.modifications
        else {
            return None;
        };
        let subtype = match *rest {
            [] => String::new(),
            [Modification::AddSubtypeWord(word)] => format!("{} ", word.read(&self.words).name()),
            _ => return None,
        };
        Some(format!(
            "{} is a {subtype}creature with base power and toughness {power}/{toughness} in \
             addition to its other types",
            self.attached_to()
        ))
    }
}

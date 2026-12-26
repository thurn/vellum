//! The text of an ability that triggers on a spell which targets permanents, and then copies one of
//! them.

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Amount, Arrival, Effect, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{Subject, Trigger};

impl Ctx {
    /// "Copy target spell, then return it to its owner's hand. You may choose new targets for
    /// the copy." The permission belongs to the copy even though the sentence names it last.
    pub(super) fn copy_then_return_spell(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::CopySpell {
                spells: spell @ Objects::Target(_),
                count: Amount::Fixed(1),
                except: None,
                new_targets: true,
                controller: Players::You,
            },
            Effect::ReturnToHand(returned),
        ] = effects
        else {
            return None;
        };
        if spell != returned {
            return None;
        }
        let copy = self.acts(("copy", "copies"), spell, "");
        let [returned]: [String; 1] = self.return_to_hand(spell).try_into().ok()?;
        Some(vec![
            format!("{copy}, then {returned}"),
            "you may choose new targets for the copy".to_owned(),
        ])
    }

    /// "Whenever you cast an instant or sorcery spell, if it targets one or more other permanents you
    /// control": a cast trigger whose spells target any number of permanents beside this one. `None`
    /// for any other.
    pub(super) fn cast_if_it_targets_others(
        &mut self,
        trigger: &Trigger,
        cast: &str,
    ) -> Option<String> {
        let Subject::A(Filter::All(
            &[
                spells,
                Filter::Targets {
                    what:
                        &Recipients::Permanents(Objects::Other(&Objects::All {
                            zone: Zone::Battlefield,
                            filter,
                        })),
                    only: false,
                },
            ],
        )) = trigger.subject
        else {
            return None;
        };
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        let others = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        Some(format!(
            "whenever {cast} {spell}, if it targets one or more other {others}"
        ))
    }

    /// "Create a token that's a copy of one of those permanents", of the permanents that the spell
    /// the ability triggered on targets.
    pub(super) fn copy_one_of_the_targets(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choose {
                player: Players::You,
                among: Objects::Other(&Objects::CarriedYouControl),
                optional: false,
                ..
            },
            Effect::CreateCopies {
                player: Players::You,
                of: Objects::Those,
                count: Amount::Fixed(1),
                except: None,
                arrival: &Arrival::NONE,
            },
        ] = effects
        else {
            return None;
        };
        (self.trigger?.reads_targets_of_a_cast())
            .then(|| vec!["create a token that's a copy of one of those permanents".to_owned()])
    }
}

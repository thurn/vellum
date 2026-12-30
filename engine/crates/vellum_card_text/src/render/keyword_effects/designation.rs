//! One template per [`DesignationEffect`]: permanents suspected, goaded, detained, renowned or
//! saddled.

use super::super::Ctx;
use crate::effect::DesignationEffect;

impl Ctx {
    /// The clauses a [`DesignationEffect`] says.
    pub(in crate::render) fn designation_effect(
        &mut self,
        effect: DesignationEffect,
    ) -> Vec<String> {
        match effect {
            DesignationEffect::Detain(objects) => vec![format!("detain {}", self.objects(objects))],
            DesignationEffect::BecomeRenowned(objects) => {
                vec![self.becomes_state(objects, "renowned")]
            }
            DesignationEffect::BecomeSaddled(objects) => {
                vec![self.becomes_state(objects, "saddled until end of turn")]
            }
            // "Suspect up to one target creature. (A suspected creature has menace and can't
            // block.)"
            DesignationEffect::Suspect(objects) => vec![format!(
                "suspect {}. (A suspected creature has menace and can't block.)",
                self.objects(objects)
            )],
            // "All suspected creatures are no longer suspected", "it's no longer suspected".
            DesignationEffect::Unsuspect(objects) => {
                let what = self.objects(objects);
                let verb = if self.is_plural(objects) { "are" } else { "is" };
                vec![format!("{what} {verb} no longer suspected")]
            }
            // "Each creature you control is no longer goaded".
            DesignationEffect::GoadNamedHere => {
                self.this_named.set(true);
                let source = self.this_word();
                vec![format!(
                    "goad all creatures with a name chosen for {source}"
                )]
            }
            DesignationEffect::Ungoad(objects) => {
                let what = self.objects(objects);
                let verb = if self.is_plural(objects) { "are" } else { "is" };
                vec![format!("{what} {verb} no longer goaded")]
            }
        }
    }
}

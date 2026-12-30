//! An ability another object has, as an effect that grants it writes it: a keyword, or the
//! ability's paragraph in quotation marks.

use super::{Ability, Ctx, GrantIx, Subject, TriggerEvent};
use crate::ZoneSet;
use crate::ability::Behavior;
use crate::continuous::Governed;
use crate::effect::Effect;

impl Ctx {
    /// An ability a continuous effect grants: a keyword as its keyword ("crew 5"), any
    /// other in quotation marks.
    pub(in crate::render) fn granted(&mut self, ix: GrantIx) -> String {
        let Some(ability) = self.face.and_then(|face| face.grants.get(ix.index())) else {
            return "[granted ability]".to_owned();
        };
        // "Enchanted creature has "Cumulative upkeep {1}."": this keyword is quoted.
        if ability.is_cumulative_upkeep() {
            let mut said = self.cumulative_upkeep(ability, false);
            if !said.ends_with('.') {
                said.push('.');
            }
            return format!("\"{said}\"");
        }
        // "Equipped creature has nonbasic landwalk."
        if let Some(walk) = crate::render::blocked_by::landwalk_given(ability, &self.words) {
            return walk;
        }
        // An attack or combat damage trigger names the creature that gains the ability.
        if ability.trigger().is_some_and(|trigger| {
            matches!(trigger.subject, Subject::This)
                && matches!(
                    trigger.event,
                    TriggerEvent::Attacks | TriggerEvent::DealsDamage { .. }
                )
        }) {
            let this = std::mem::replace(&mut self.this, crate::render::THIS_CREATURE.to_owned());
            let text = self.quoted(ability);
            self.this = this;
            return text;
        }
        // "When this creature dies", granted by an instant or sorcery, is about the creature
        // that has the ability and not about the spell.
        let dies = |trigger: &crate::Trigger| {
            trigger.event == TriggerEvent::Dies && matches!(trigger.subject, Subject::This)
        };
        // "Enchanted creature has "When this creature dies, ..."" likewise.
        if ability.trigger().is_some_and(dies)
            && (self.face.is_some_and(crate::Face::is_instant_or_sorcery)
                || self.attached_to() == "enchanted creature")
        {
            let this = std::mem::replace(&mut self.this, crate::render::THIS_CREATURE.to_owned());
            let text = self.quoted(ability);
            self.this = this;
            // "Return it": the trigger just named the creature whose card this is.
            return text.replacen("return this card", "return it", 1);
        }
        // "This creature's power and toughness are each equal to [amount]", of what becomes a
        // creature with an ability that sets its size.
        if let Some(crate::LayerSpec {
            affected: crate::Objects::This,
            condition: None,
            modifications: [crate::Modification::SetBasePt(power, toughness)],
        }) = ability.layer()
            && power == toughness
            && !matches!(power, crate::Amount::Fixed(_) | crate::Amount::X)
        {
            return format!(
                "\"{} power and toughness are each equal to {}.\"",
                crate::render::words::capitalized(&crate::render::words::possessive(
                    crate::render::THIS_CREATURE
                )),
                self.amount(**power)
            );
        }
        // What a card gains in exile names it "this card", and what a token gains with a link to
        // the card exiled for it names it "this token".
        // "Enchanted creature has "{2}{R}: Target creature can't block this creature this
        // turn."": the object of the granted ability is the creature that has it.
        let blocks_itself = ability.trigger().is_none()
            && ability.layer().is_none()
            && self.attached_to() == "enchanted creature"
            && matches!(ability.body(), Behavior::Data(effect) if effect.any(&|instruction| {
                matches!(
                    instruction,
                    Effect::ChangeRule { rule, .. }
                        if matches!(
                            rule.what,
                            Governed::BlockedBy { attackers: crate::Objects::This, .. }
                        )
                )
            }));
        let holder = if blocks_itself {
            crate::render::THIS_CREATURE
        } else if ability.zones() == ZoneSet::EXILE {
            "this card"
        } else if self.links_what_it_exiles() {
            "this token"
        } else {
            return self.quoted(ability);
        };
        let this = std::mem::replace(&mut self.this, holder.to_owned());
        let text = self.quoted(ability);
        self.this = this;
        text
    }

    /// Whether the granted ability is the foretell whose cost the card's mana cost gives
    /// ([`Ability::foretell_for_less`]).
    pub(in crate::render) fn gives_foretell(&self, ix: GrantIx) -> bool {
        self.face
            .and_then(|face| face.grants.get(ix.index()))
            .is_some_and(Ability::is_foretell_for_less)
    }

    /// Two granted abilities whose text is one sentence, the second marked as in the paragraph of
    /// the first: "You can't lose the game and your opponents can't win the game.", or "When this
    /// creature enters and at the beginning of your upkeep, ..." of two triggers of one effect.
    pub(in crate::render) fn granted_together(
        &mut self,
        first: GrantIx,
        next: Option<&crate::Modification>,
    ) -> Option<String> {
        let Some(crate::Modification::Grant(second)) = next else {
            return None;
        };
        let given = |ix: GrantIx| self.face.and_then(|face| face.grants.get(ix.index()));
        // "Have modular 1" is both of the keyword's abilities (see CR 702.43a).
        if given(first).is_some_and(|ability| ability.modular_count().is_some())
            && given(*second).is_some_and(Ability::is_modular_dies)
        {
            return Some(self.granted(first));
        }
        let shares = given(*second).is_some_and(Ability::shares_paragraph);
        if !shares {
            return None;
        }
        if let Some(text) = self.entering_and_another(first, *second) {
            return Some(text);
        }
        let (first, second) = (self.granted(first), self.granted(*second));
        let first = first.strip_suffix(".\"")?;
        let second = crate::render::words::uncapitalized(second.strip_prefix('"')?);
        Some(format!("{first} and {second}"))
    }

    /// Two granted triggers with one effect, on entering and on leaving, "When this creature
    /// enters or leaves the battlefield, draw a card.", or on entering and at the beginning of a step,
    /// "When this creature enters and at the beginning of your upkeep, ..." The two events can't be
    /// one, so one sentence says both abilities.
    fn entering_and_another(&mut self, first: GrantIx, second: GrantIx) -> Option<String> {
        let face = self.face?;
        let enters = face.grants.get(first.index())?;
        let other = face.grants.get(second.index())?;
        let is_this = |ability: &Ability, event| {
            (ability.trigger()).is_some_and(|trigger| trigger.is_this(event))
        };
        let at_a_step =
            (other.trigger()).is_some_and(|trigger| matches!(trigger.event, TriggerEvent::Step(_)));
        if !is_this(enters, TriggerEvent::Enters)
            || !(at_a_step || is_this(other, TriggerEvent::Leaves))
        {
            return None;
        }
        let text = self.apart(|ctx| crate::render::card::merged(ctx, enters, other))?;
        Some(format!("\"{text}\""))
    }

    /// What `write` says of another object's ability, which leaves what the sentence around it
    /// has named as it was.
    fn apart<T>(&mut self, write: impl FnOnce(&mut Self) -> T) -> T {
        let saved = (
            self.targets,
            std::mem::take(&mut self.mentioned),
            self.trigger,
            self.ability,
            // A "may" about the instruction that grants the ability is still to be said.
            self.may,
        );
        let written = write(self);
        (
            self.targets,
            self.mentioned,
            self.trigger,
            self.ability,
            self.may,
        ) = saved;
        written
    }

    /// An ability another object has, as a granted ability or a token's ability is written: a
    /// keyword as it is, anything else in quotation marks.
    pub(in crate::render) fn quoted(&mut self, ability: &Ability) -> String {
        if let Some(text) = self.designation_paragraph(ability) {
            return text;
        }
        if let Some(keyword) = self.keyword_line(ability, false) {
            // A keyword whose cost follows a dash is a sentence of its own, quoted as
            // written: have "Ward—Pay 2 life."
            if keyword.ends_with('.') && keyword.contains('\u{2014}') {
                return format!("\"{keyword}\"");
            }
            return crate::render::words::uncapitalized(&keyword);
        }
        let text = self.apart(|ctx| ctx.paragraph(ability));
        // Whose "you" it is shows only outside the quotation marks.
        let who = if ability.is_for_granter() {
            " Only you may activate this ability."
        } else {
            ""
        };
        format!("\"{text}\"{who}")
    }
}

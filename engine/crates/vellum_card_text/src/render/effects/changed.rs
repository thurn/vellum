//! The words of an effect that changes the characteristics of objects for a time.

use crate::Subtype;
use crate::continuous::{Duration, Modification};
use crate::effect::Objects;
use crate::render::Ctx;
use crate::render::words::duration_suffix;

impl Ctx {
    /// "[Objects] get +1/+1 and gain flying until end of turn" ([`crate::Effect::Modify`]).
    pub(super) fn modified(
        &mut self,
        objects: Objects,
        modifications: &'static [Modification],
        duration: Duration,
    ) -> Vec<String> {
        if let &[Modification::GrantEscapeFor(exiles)] = modifications {
            return self.gains_escape(objects, exiles, duration);
        }
        if let &[Modification::GrantEscapeAt { mana, exile }] = modifications {
            return vec![self.gains_escape_at(objects, (mana, exile), duration)];
        }
        if let Some(said) = self.borrowed_at_once(objects, modifications, duration) {
            return vec![said];
        }
        if let Some(said) = self.shrinks_by_paid(objects, modifications, duration) {
            return vec![said];
        }
        if let Some(said) = self.chosen_becomes_artifact_creature(objects, modifications, duration)
        {
            return said;
        }
        if let Some(said) = self.targeted_lands_become_creatures(objects, modifications, duration) {
            return said;
        }
        if let Some((text, still_land)) = self.animate(objects, modifications) {
            // After a quoted ability, a duration would read as part of the quotation.
            if duration == Duration::EndOfTurn && still_land && text.ends_with('"') {
                return vec![
                    format!("until end of turn, {text}"),
                    "it's still a land".to_owned(),
                ];
            }
            // "Until end of turn, this enchantment becomes a Monk Avatar creature in addition to its
            // other types and gains "[ability]"".
            if duration == Duration::EndOfTurn
                && text.ends_with('"')
                && text.contains(" and gains \"")
            {
                return vec![format!("until end of turn, {text}")];
            }
            let still = match (still_land, objects) {
                (false, _) => "",
                (true, Objects::Target(_)) => " that's still a land",
                (true, Objects::This) if self.is_a_cave() => ". It's still a Cave land",
                (true, _) => ". It's still a land",
            };
            // "Until your next turn, target artifact you control becomes a 5/5 creature in addition
            // to its other types."
            if duration == Duration::UntilYourNextTurn
                && matches!(objects, Objects::Target(_))
                && still.is_empty()
            {
                return vec![format!("until your next turn, {text}")];
            }
            let duration = duration_suffix(duration, &self.this);
            // "Becomes a 3/3 creature that's still a land until end of turn."
            return vec![if matches!(objects, Objects::Target(_)) {
                format!("{text}{still}{duration}")
            } else {
                format!("{text}{duration}{still}")
            }];
        }
        if duration == Duration::EndOfTurn
            && let Some(text) = self.set_base_pt_and_add_creature_type(objects, modifications)
        {
            return vec![text];
        }
        if let Duration::WhileAffectedHas(kind) = duration {
            return vec![self.modify_while_it_has(objects, modifications, kind)];
        }
        let text = self.modify_lasting(objects, modifications, duration);
        if matches!(duration, Duration::WhileSourceTappedAnd(_)) {
            let lasts = crate::render::while_it_has::while_tapped_and_weaker(&self.this);
            return vec![format!("{text} {lasts}")];
        }
        if let Duration::WhileAffectedMatches(filter) = duration {
            let who = self.affected_again(objects);
            let lasts = crate::render::while_it_has::while_it_is(filter, &who);
            return vec![format!("{text} {lasts}")];
        }
        if let Some(text) = crate::render::combined::leading_duration(&text, duration) {
            return vec![text];
        }
        // A spell that gives all of them a keyword first and then a size it works out says how
        // long first: "Until end of turn, creatures you control gain trample and get +X/+X,
        // where X is ...".
        if duration == Duration::EndOfTurn
            && matches!(objects, Objects::All { .. })
            && matches!(modifications, [Modification::AddKeywords(_), ..])
            && crate::render::modify::sizes_vary(modifications)
            && self
                .ability
                .is_some_and(|ability| ability.kind() == crate::AbilityKind::Spell)
        {
            return vec![format!("until end of turn, {text}")];
        }
        // "Until end of turn, Angels you control gain "{T}: ...": after a quoted ability the
        // duration would read as part of the quotation.
        if duration == Duration::EndOfTurn
            && matches!(objects, Objects::All { .. })
            && matches!(modifications, [Modification::Grant(_)])
            && text.ends_with('"')
        {
            return vec![format!("until end of turn, {text}")];
        }
        let after = self.duration_after(duration);
        if self.wording.is_some_and(|wording| wording.duration_first())
            && let Some(duration) = after.strip_prefix(' ')
        {
            return vec![format!("{duration}, {text}")];
        }
        vec![crate::render::modify::with_duration(
            &text,
            modifications,
            duration,
            &after,
        )]
    }

    /// Whether the face is a Cave, whose land type is named where it says it is still a land.
    fn is_a_cave(&self) -> bool {
        self.face
            .is_some_and(|face| face.subtypes.read(&self.words).contains(Subtype::Cave))
    }

    /// "Exile them, then meld them into [result]".
    pub(super) fn meld_text(&self) -> String {
        let into = self.meld.map_or("[its meld result]", |(_, into)| into);
        format!("exile them, then meld them into {into}")
    }
}

/// Whether a behavior is effect data that says nothing: an Aura's spell, which only
/// targets.
pub(in crate::render) fn says_nothing(body: crate::ability::Behavior) -> bool {
    matches!(
        body,
        crate::ability::Behavior::Data(crate::effect::Effect::Sequence([]))
    )
}

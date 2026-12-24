//! What a mana ability's mana may be spent on ([`ManaRestriction`]).

use super::super::Ctx;
use super::super::abilities::sentences;
use super::super::filters::Kind;
use super::super::words::duration_suffix;
use crate::continuous::{Duration, Governed, Modification, RuleChange, When};
use crate::effect::{Effect, Objects};
use crate::filter::Filter;
use crate::ids::ZoneSet;
use crate::{AbilityIx, AlsoPays, Behavior, ManaRestriction, Rider};

impl Ctx {
    /// "Spend this mana only to cast a creature spell of the chosen type, and that spell
    /// can't be countered." or "This mana can't be spent to cast a nonartifact spell."
    /// ([CR 106.6]).
    ///
    /// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
    pub(in crate::render) fn spend_only(
        &mut self,
        restriction: &'static ManaRestriction,
        made: &str,
    ) -> String {
        let named = match restriction.rider {
            Some(Rider::Gains {
                spells,
                modifications,
                duration,
            }) => Some(self.gained_as_spent(spells, modifications, duration)),
            Some(Rider::Triggers { ability, .. }) => Some(self.triggered_as_spent(ability)),
            Some(Rider::Rule(_)) | None => None,
        };
        // Mana that pays for anything says only what it does to the spells its rider names.
        if restriction.also == AlsoPays::Everything
            && restriction.cast == Filter::Any
            && let Some(rider) = named
        {
            return rider;
        }
        let only = self.spend_only_on(restriction, made);
        match named {
            Some(rider) => format!("{only} {rider}"),
            None => only,
        }
    }

    /// "If that mana is spent on a Dragon creature spell, it gains haste until end of turn."
    fn gained_as_spent(
        &mut self,
        spells: Filter,
        modifications: &'static [Modification],
        duration: Duration,
    ) -> String {
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        self.it_next.set(true);
        let change = self.modify(Objects::This, modifications);
        self.it_next.set(false);
        let lasts = duration_suffix(duration, &self.this);
        format!("If that mana is spent on {spell}, {change}{lasts}.")
    }

    /// "When that mana is spent to cast a red instant or sorcery spell, copy that spell and you
    /// may choose new targets for the copy."
    fn triggered_as_spent(&mut self, ability: AbilityIx) -> String {
        let Some(ability) = self
            .face
            .and_then(|face| face.abilities.get(ability.index()))
        else {
            return "[an ability of no face]".to_owned();
        };
        let mut clauses = self.delayed(ability);
        if let Behavior::Data(Effect::CopySpell {
            new_targets: true, ..
        }) = ability.body()
            && let [copy, targets] = clauses.as_slice()
        {
            clauses = vec![format!("{copy} and {targets}")];
        }
        sentences(&clauses)
    }

    /// The spells whose casting triggers the ability being written as this face's mana is spent
    /// on them ([`Rider::Triggers`]), if mana of the face does.
    pub(in crate::render) fn triggering_mana(&self) -> Option<Filter> {
        let (face, trigger) = (self.face?, self.trigger?);
        face.abilities.iter().find_map(|mana| {
            let Some(Rider::Triggers { spells, ability }) = mana.spend()?.rider else {
                return None;
            };
            let named = face.abilities.get(ability.index())?.trigger()?;
            std::ptr::eq(named, trigger).then_some(spells)
        })
    }

    /// "when that mana is spent to cast a red instant or sorcery spell"
    pub(in crate::render) fn mana_spent_on(&mut self, spells: Filter) -> String {
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        format!("when that mana is spent to cast {spell}")
    }

    /// [`Ctx::spend_only`] less a rider that names the spells it is about.
    fn spend_only_on(&mut self, restriction: &'static ManaRestriction, made: &str) -> String {
        if restriction.also == AlsoPays::Everything {
            let spell = self
                .noun(Filter::Not(&restriction.cast), Kind::Spell)
                .indefinite(Kind::Spell);
            return format!("This mana can't be spent to cast {spell}.");
        }
        let spell = self
            .noun(restriction.cast, Kind::Spell)
            .indefinite(Kind::Spell);
        let rider = match restriction.rider {
            Some(Rider::Rule(&RuleChange {
                what: Governed::Counter(_),
                when: When::Never,
                ..
            })) => ", and that spell can't be countered",
            Some(Rider::Rule(_)) => ", and that spell is changed",
            Some(Rider::Gains { .. } | Rider::Triggers { .. }) | None => "",
        };
        if let AlsoPays::AbilitiesOf(&abilities) = restriction.also {
            // "Spend this mana only to cast colorless Eldrazi spells or activate abilities of
            // colorless Eldrazi.": Oracle text says both halves in the plural.
            let spells = self.noun(restriction.cast, Kind::Spell).plural(Kind::Spell);
            let sources = self
                .noun(abilities, Kind::Permanent)
                .plural(Kind::Permanent);
            return format!(
                "Spend this mana only to cast {spells} or activate abilities of \
                 {sources}{rider}."
            );
        }
        if let AlsoPays::AbilitiesOfSources(&abilities) = restriction.also
            && matches!(restriction.cast, Filter::AnyOf([]))
        {
            // "Spend this mana only to activate abilities."
            if abilities == Filter::Any {
                return format!("Spend this mana only to activate abilities{rider}.");
            }
            // "Spend this mana only to activate abilities of artifact sources."
            let sources = self.noun(abilities, Kind::Source).plural(Kind::Source);
            return format!("Spend this mana only to activate abilities of {sources}{rider}.");
        }
        if let AlsoPays::AbilitiesOfSources(&abilities) = restriction.also {
            // "Spend this mana only to cast an Ally spell or activate an ability of an Ally
            // source."
            let source = self.noun(abilities, Kind::Source).indefinite(Kind::Source);
            return format!(
                "Spend this mana only to cast {spell} or activate an ability of {source}{rider}."
            );
        }
        if restriction.also == AlsoPays::EquipAbilities {
            return format!(
                "Spend this mana only to cast {spell} or activate an equip ability{rider}."
            );
        }
        if restriction.also == AlsoPays::UnlockCosts {
            // "Spend this mana only to cast Room spells and unlock doors."
            let spells = self.noun(restriction.cast, Kind::Spell).plural(Kind::Spell);
            return format!("Spend this mana only to cast {spells} and unlock doors{rider}.");
        }
        // "Spend this mana only to cast a spell from anywhere other than your hand."
        if restriction.from == ZoneSet::OUTSIDE_HAND {
            return format!(
                "Spend this mana only to cast {spell} from anywhere other than your hand{rider}."
            );
        }
        if let Filter::AnyOf(groups) = restriction.cast
            && groups.iter().all(|group| matches!(group, Filter::All(_)))
            && restriction.from == ZoneSet::ALL
        {
            // "Spend this mana only to cast creature spells with mana value 4 or greater or
            // creature spells with {X} in their mana costs.": a plural noun for each group.
            let spells = self.noun(restriction.cast, Kind::Spell).plural(Kind::Spell);
            return format!("Spend this mana only to cast {spells}{rider}.");
        }
        if restriction.from != ZoneSet::ALL {
            // "Spend this mana only to cast spells from exile.": the plural, before the zones.
            let spells = self.noun(restriction.cast, Kind::Spell).plural(Kind::Spell);
            let zones: Vec<_> = restriction
                .from
                .iter()
                .map(|zone| super::super::filters::zone_name(zone).to_owned())
                .collect();
            let zones = super::super::words::list(&zones, "or");
            return format!("Spend this mana only to cast {spells} from {zones}{rider}.");
        }
        // "Spend this mana only to cast Dragon spells": mana made two or more at a time may
        // pay for several.
        if restriction.rider.is_none() && adds_several(made) {
            let spells = self.noun(restriction.cast, Kind::Spell).plural(Kind::Spell);
            return format!("Spend this mana only to cast {spells}.");
        }
        format!("Spend this mana only to cast {spell}{rider}.")
    }
}

/// Whether the text that adds the mana adds two or more: "Add {C}{C}" or "add three mana".
fn adds_several(made: &str) -> bool {
    made.split_once("dd ").is_some_and(|(_, what)| {
        let what = what.split('.').next().unwrap_or(what);
        what.contains("}{") || what.starts_with("two mana") || what.starts_with("three mana")
    })
}

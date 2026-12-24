//! What a mana ability's mana may be spent on ([`ManaRestriction`]).

use super::super::Ctx;
use super::super::filters::Kind;
use crate::continuous::{Governed, RuleChange, When};
use crate::filter::Filter;
use crate::ids::ZoneSet;
use crate::{AlsoPays, ManaRestriction};

impl Ctx {
    /// "Spend this mana only to cast a creature spell of the chosen type, and that spell
    /// can't be countered." or "This mana can't be spent to cast a nonartifact spell."
    /// ([CR 106.6]).
    ///
    /// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
    pub(in crate::render) fn spend_only(
        &mut self,
        restriction: &'static ManaRestriction,
    ) -> String {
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
            Some(&RuleChange {
                what: Governed::Counter(_),
                when: When::Never,
                ..
            }) => ", and that spell can't be countered",
            Some(_) => ", and that spell is changed",
            None => "",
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
        format!("Spend this mana only to cast {spell}{rider}.")
    }
}

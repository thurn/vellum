//! What a mana ability's mana may be spent on ([`ManaRestriction`]).

use super::super::Ctx;
use super::super::abilities::sentences;
use super::super::filters::Kind;
use super::super::replacements::additional;
use super::super::words::duration_suffix;
use crate::Types;
use crate::continuous::{Duration, Governed, Modification, RuleChange, When};
use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Objects, Players};
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::{AbilityIx, ActionSet, AlsoPays, Behavior, ManaRestriction, Rider};

impl Ctx {
    /// "You may spend mana as though it were mana of any color to cast Case spells."
    pub(super) fn spends_as_any_color(&mut self, who: &str, filter: Filter) -> String {
        // The player the rule is for is its only caster: "spells you don't own".
        let spells = if filter == Filter::Not(&Filter::OwnedByController) && who == "you" {
            "spells you don't own".to_owned()
        } else {
            self.noun(filter, Kind::Spell).plural(Kind::Spell)
        };
        format!("{who} may spend mana as though it were mana of any color to cast {spells}")
    }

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
            }) => Some(self.gained_as_spent(spells, modifications, duration, made)),
            Some(
                Rider::Triggers { ability, .. }
                | Rider::TriggersThisTurn { ability, .. }
                | Rider::CopyPaidAction { ability }
                | Rider::OfferExileOnResolution { ability, .. },
            ) => Some(self.triggered_as_spent(ability)),
            // A paragraph of its own says what triggers ([`Ctx::whenever_cast_with_its_mana`]).
            Some(Rider::WheneverCast { .. }) => Some(String::new()),
            Some(Rider::EntersWithCounters {
                spells,
                counter,
                amount,
            }) => Some(self.entering_as_spent(spells, counter, amount, made)),
            Some(Rider::EntersWithCountersBy {
                spells,
                counter,
                amount,
            }) => Some(self.entering_by_as_spent(spells, counter, *amount)),
            Some(Rider::RuleFor { spells, rule }) => Some(self.ruled_as_spent(spells, rule, made)),
            Some(Rider::Rule(_)) | None => None,
        };
        // Mana that pays for anything says only what it does to the spells its rider names.
        if restriction.also == AlsoPays::Everything
            && restriction.cast == Filter::Any
            && let Some(rider) = named
        {
            return rider;
        }
        let only = if restriction.cast == Filter::YOUR_COMMANDER_CARD
            && restriction.also == AlsoPays::Nothing
            && restriction.from == ZoneSet::ALL
        {
            "Spend this mana only to cast your commander.".to_owned()
        } else {
            self.spend_only_on(restriction, made)
        };
        match named {
            Some(rider) if !rider.is_empty() => format!("{only} {rider}"),
            Some(_) | None => only,
        }
    }

    /// "Mana of any type can be spent to activate Sharkey's abilities."
    pub(super) fn spends_any_type_to_activate(&mut self, of: Objects) -> String {
        let of = self.objects(of);
        format!("mana of any type can be spent to activate {of}'s abilities")
    }

    /// "You may spend blue mana as though it were mana of any color to pay the activation costs of
    /// this creature's abilities."
    pub(super) fn spends_color_to_activate(
        &mut self,
        who: &str,
        color: crate::ManaColor,
        of: Objects,
    ) -> String {
        let color = format!("{color:?}").to_lowercase();
        let of = self.objects(of);
        format!(
            "{who} may spend {color} mana as though it were mana of any color to pay the \
             activation costs of {of}'s abilities"
        )
    }

    /// "If that mana is spent on a Dragon creature spell, it gains haste until end of turn."
    fn gained_as_spent(
        &mut self,
        spells: Filter,
        modifications: &'static [Modification],
        duration: Duration,
        made: &str,
    ) -> String {
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        self.it_next.set(true);
        let change = self.modify(Objects::This, modifications);
        self.it_next.set(false);
        let lasts = duration_suffix(duration, &self.this);
        // One of several mana made together is enough: "If any of that mana is spent on".
        let mana = if adds_several(made) {
            "any of that mana"
        } else {
            "that mana"
        };
        format!("If {mana} is spent on {spell}, {change}{lasts}.")
    }

    /// "If that mana is spent on an instant or sorcery spell, that spell can't be countered."
    fn ruled_as_spent(&mut self, spells: Filter, rule: &RuleChange, made: &str) -> String {
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        let mana = if adds_several(made) {
            "any of that mana"
        } else {
            "that mana"
        };
        let change = match (rule.what, rule.when) {
            (Governed::Counter(_), When::Never) => "can't be countered",
            _ => "is changed",
        };
        format!("If {mana} is spent on {spell}, that spell {change}.")
    }

    /// "If that mana is spent on a multicolored creature spell, that creature enters with an
    /// additional +1/+1 counter on it."
    fn entering_as_spent(
        &mut self,
        spells: Filter,
        counter: CounterKind,
        amount: u8,
        made: &str,
    ) -> String {
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        // The permanent is named by what the spell is: "that creature".
        let permanent = if spell.contains("creature") {
            "that creature"
        } else {
            "that permanent"
        };
        let counters = additional(amount, counter);
        let mana = if adds_several(made) {
            "any of that mana"
        } else {
            "that mana"
        };
        format!("If {mana} is spent on {spell}, {permanent} enters with {counters} on it.")
    }

    /// "If you spend this mana to cast your commander, it enters with a number of additional +1/+1
    /// counters on it equal to the number of times it's been cast from the command zone this game."
    fn entering_by_as_spent(
        &mut self,
        spells: Filter,
        counter: CounterKind,
        amount: Amount,
    ) -> String {
        let spell = if spells == Filter::YOUR_COMMANDER_CARD {
            "your commander".to_owned()
        } else {
            self.noun(spells, Kind::Spell).indefinite(Kind::Spell)
        };
        format!(
            "If you spend this mana to cast {spell}, it enters with a number of additional {} \
             counters on it equal to {}.",
            counter.name(),
            self.amount(amount)
        )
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
        // The mana ability's paragraph ends with what the X of the triggered one is.
        let outer = std::mem::replace(&mut self.where_x, ability.says_where_x());
        let mut clauses = self.delayed(ability);
        self.where_x = outer;
        if let Behavior::Data(Effect::CopySpell {
            new_targets: true, ..
        }) = ability.body()
            && !self.copies_paid_action(ability)
            && let [copy, targets] = clauses.as_slice()
        {
            clauses = vec![format!("{copy} and {targets}")];
        }
        sentences(&clauses)
    }

    /// Whether the face's mana has `ability` trigger on an activated ability it is spent on too
    /// ([`Rider::CopyPaidAction`]).
    fn copies_paid_action(&self, ability: &crate::Ability) -> bool {
        self.face.is_some_and(|face| {
            (face.abilities.iter().filter_map(|mana| mana.spend()?.rider)).any(|rider| {
                matches!(rider, Rider::CopyPaidAction { ability: named }
                    if (face.abilities.get(named.index()))
                        .is_some_and(|named| std::ptr::eq(named, ability)))
            })
        })
    }

    /// What this face's mana does to trigger the ability being written as the mana is spent on a
    /// spell or an activated ability ([`Rider::triggers`]), if mana of the face does.
    pub(in crate::render) fn triggering_mana(&self) -> Option<Rider> {
        let (face, trigger) = (self.face?, self.trigger?);
        let names_it = |restriction: &ManaRestriction| {
            let rider = restriction.rider?;
            let named = face.abilities.get(rider.triggers()?.index())?.trigger()?;
            std::ptr::eq(named, trigger).then_some(rider)
        };
        face.abilities.iter().find_map(|mana| {
            let mut found = mana.spend().and_then(names_it);
            // Or mana that an instruction of the ability adds, as a loyalty ability's does.
            mana.restricted_mana(&mut |restriction| {
                found = found.or_else(|| names_it(restriction));
            });
            found
        })
    }

    /// Whether `ability` of the face is one that triggers as a spell is cast with the face's mana
    /// ([`Rider::WheneverCast`]), which is a paragraph of its own.
    pub(in crate::render) fn whenever_cast_with_its_mana(&self, ability: &crate::Ability) -> bool {
        self.face.is_some_and(|face| {
            (face.abilities.iter().filter_map(|mana| mana.spend()?.rider)).any(|rider| {
                matches!(rider, Rider::WheneverCast { ability: named, .. }
                    if (face.abilities.get(named.index()))
                        .is_some_and(|named| std::ptr::eq(named, ability)))
            })
        })
    }

    /// "when that mana is spent to cast a red instant or sorcery spell", or "whenever you cast a
    /// permanent spell using mana produced by The Myriad Pools".
    pub(in crate::render) fn mana_spent_on(&mut self, rider: Rider) -> String {
        if matches!(rider, Rider::CopyPaidAction { .. }) {
            return "when you spend this mana to cast a spell or activate an ability".to_owned();
        }
        let spells = rider.spells().unwrap_or(Filter::Any);
        if spells == Filter::YOUR_COMMANDER_CARD && matches!(rider, Rider::Triggers { .. }) {
            return "when you spend this mana to cast your commander".to_owned();
        }
        let spell = self.noun(spells, Kind::Spell).indefinite(Kind::Spell);
        if matches!(rider, Rider::WheneverCast { .. }) {
            return format!(
                "whenever you cast {spell} using mana produced by {}",
                self.this
            );
        }
        if matches!(rider, Rider::TriggersThisTurn { .. }) {
            return format!("when you spend this mana to cast {spell} this turn");
        }
        if matches!(rider, Rider::OfferExileOnResolution { .. }) || self.names_you_spending() {
            return format!("when you spend this mana to cast {spell}");
        }
        format!("when that mana is spent to cast {spell}")
    }

    /// "Activate an ability of an Ally source", said after "to cast an Ally spell or". Any ability
    /// is of some source, so of every source the text names none: "to cast an artifact spell or to
    /// activate an ability".
    fn activate_of_source(&mut self, sources: Filter) -> String {
        if sources == Filter::Any {
            return "to activate an ability".to_owned();
        }
        let source = self.noun(sources, Kind::Source).indefinite(Kind::Source);
        format!("activate an ability of {source}")
    }

    /// "Spend this mana only to cast outlaw spells or activate abilities of outlaw sources."
    fn spend_on_sources(
        &mut self,
        restriction: &ManaRestriction,
        abilities: Filter,
        made: &str,
        spell: &str,
        rider: &str,
    ) -> String {
        if matches!(restriction.cast, Filter::AnyOf([])) {
            if abilities == Filter::Any {
                return format!("Spend this mana only to activate abilities{rider}.");
            }
            let sources = self.noun(abilities, Kind::Source).plural(Kind::Source);
            return format!("Spend this mana only to activate abilities of {sources}{rider}.");
        }
        if adds_several(made) && abilities != Filter::Any {
            let spells = self.noun(restriction.cast, Kind::Spell).plural(Kind::Spell);
            let sources = self.noun(abilities, Kind::Source).plural(Kind::Source);
            return format!(
                "Spend this mana only to cast {spells} or activate abilities of {sources}{rider}."
            );
        }
        let activate = self.activate_of_source(abilities);
        format!("Spend this mana only to cast {spell} or {activate}{rider}.")
    }

    /// What mana says that pays for one kind of cost and no other spell or ability.
    fn spent_on_one_thing(&self, also: AlsoPays) -> Option<String> {
        if also == AlsoPays::CumulativeUpkeep {
            Some("Spend this mana only to pay cumulative upkeep costs.".to_owned())
        } else if also == AlsoPays::LastExiledWithThis {
            Some(format!(
                "Spend this mana only to cast the last card exiled with {}.",
                self.this
            ))
        } else {
            None
        }
    }

    /// "This mana can't be spent to cast a nonartifact spell.", or "spells from your hand", of
    /// mana that pays for everything else.
    fn never_spent_on(&mut self, restriction: &'static ManaRestriction) -> String {
        if restriction.cast == Filter::Any && restriction.from == ZoneSet::OUTSIDE_HAND {
            return "This mana can't be spent to cast spells from your hand.".to_owned();
        }
        if restriction.cast == Filter::AnyOf(&[]) {
            return "This mana can't be spent to cast spells.".to_owned();
        }
        let spell = self
            .noun(Filter::Not(&restriction.cast), Kind::Spell)
            .indefinite(Kind::Spell);
        format!("This mana can't be spent to cast {spell}.")
    }

    /// [`Ctx::spend_only`] less a rider that names the spells it is about.
    fn spend_only_on(&mut self, restriction: &'static ManaRestriction, made: &str) -> String {
        if restriction.also == AlsoPays::EverythingButGeneric {
            return "This mana can't be spent to pay generic mana costs.".to_owned();
        }
        if restriction.also == AlsoPays::Everything {
            return self.never_spent_on(restriction);
        }
        // "Spend this mana only on costs that contain {X}."
        if restriction.also == AlsoPays::CostsWithX {
            return "Spend this mana only on costs that contain {X}.".to_string();
        }
        if let Some(said) = self.spent_on_one_thing(restriction.also) {
            return said;
        }
        let spell = self.restricted_spell(restriction, made);
        let rider = also_to_the_spell(restriction.rider);
        if let AlsoPays::AbilitiesOf(&abilities) = restriction.also
            && matches!(restriction.cast, Filter::AnyOf([]))
        {
            // "Spend this mana only to activate an ability of a creature."
            let source = self
                .noun(abilities, Kind::Permanent)
                .indefinite(Kind::Permanent);
            return format!("Spend this mana only to activate an ability of {source}{rider}.");
        }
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
        if let AlsoPays::AbilitiesOfSources(&abilities) = restriction.also {
            return self.spend_on_sources(restriction, abilities, made, &spell, rider);
        }
        if let AlsoPays::AbilitiesOrColorlessCost(&abilities) = restriction.also {
            // "Spend this mana only to cast a colorless spell, activate an ability of a colorless
            // permanent, or pay a cost that contains {C}."
            let permanent = self
                .noun(abilities, Kind::Permanent)
                .indefinite(Kind::Permanent);
            return format!(
                "Spend this mana only to cast {spell}, activate an ability of {permanent}, \
                 or pay a cost that contains {{C}}{rider}."
            );
        }
        if restriction.also == AlsoPays::PowerUp && matches!(restriction.cast, Filter::AnyOf([])) {
            return format!("Spend this mana only to activate power-up abilities{rider}.");
        }
        if let Some(phrase) = match restriction.also {
            AlsoPays::EquipAbilities => Some("activate an equip ability"),
            AlsoPays::PowerUp => Some("activate a power-up ability"),
            AlsoPays::ClassLevel => Some("to gain a Class level"),
            AlsoPays::Disturb => Some("pay a disturb cost"),
            _ => None,
        } {
            return if restriction.also == AlsoPays::Disturb {
                format!("Spend this mana only to {phrase} or cast {spell}{rider}.")
            } else {
                format!("Spend this mana only to cast {spell} or {phrase}{rider}.")
            };
        }
        if let AlsoPays::SpecialActions(actions) = restriction.also {
            let several = adds_several(made);
            return self.spent_on_actions(restriction.cast, actions, &spell, several, rider);
        }
        if let Some(said) = spent_from_a_place(restriction, &spell, rider, made) {
            return said;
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
            let mut spells = self.noun(restriction.cast, Kind::Spell).plural(Kind::Spell);
            // "Instant and sorcery spells": the same spells, named as two groups.
            if (self.wording).is_some_and(|wording| wording.names_and_spells()) {
                spells = spells.replace(" or ", " and ");
            }
            // The color of the mana, which the sentence before named.
            if made.contains("of the chosen color") {
                spells = spells.replace("of the chosen color", "of that color");
            }
            return format!("Spend this mana only to cast {spells}.");
        }
        format!("Spend this mana only to cast {spell}{rider}.")
    }

    /// The spell a single payment can cast. A planeswalker subtype in a pair of
    /// alternatives keeps its own article and spell type.
    fn restricted_spell(&mut self, restriction: &ManaRestriction, made: &str) -> String {
        if restriction.also == AlsoPays::Nothing
            && restriction.from == ZoneSet::ALL
            && !adds_several(made)
            && let Filter::AnyOf([other @ Filter::SubtypeWord(_), Filter::All(parts)]) =
                restriction.cast
            && let [
                Filter::SubtypeWord(subtype),
                Filter::Types(Types::PLANESWALKER),
            ]
            | [
                Filter::Types(Types::PLANESWALKER),
                Filter::SubtypeWord(subtype),
            ] = *parts
        {
            // Say the type and its subtype together, with a separate article for each spell.
            let other = self.noun(*other, Kind::Spell).indefinite(Kind::Spell);
            let subtype = super::super::words::with_article(subtype.read(&self.words).name());
            format!("{other} or {subtype} planeswalker spell")
        } else {
            self.noun(restriction.cast, Kind::Spell)
                .indefinite(Kind::Spell)
        }
    }

    /// The words for mana that pays for special actions: "Spend this mana only to cast Room
    /// spells and unlock doors.", "Spend this mana only to cast an enchantment spell, unlock a
    /// door, or turn a permanent face up.", "Spend this mana only to cast face-down spells or to
    /// turn creatures face up." and, where `cast` accepts no spell, "Spend this mana only to turn
    /// permanents face up."
    fn spent_on_actions(
        &mut self,
        cast: Filter,
        actions: ActionSet,
        spell: &str,
        several: bool,
        rider: &str,
    ) -> String {
        let unlock = actions.contains(ActionSet::UNLOCK_DOOR);
        let turn = actions.contains(ActionSet::TURN_FACE_UP);
        let spells = !matches!(cast, Filter::AnyOf([]));
        if spells && actions == ActionSet::TURN_CREATURE_FACE_UP {
            let spells = self.noun(cast, Kind::Spell).plural(Kind::Spell);
            return format!(
                "Spend this mana only to cast {spells} or to turn creatures face up{rider}."
            );
        }
        // "Spend this mana only to foretell a card from your hand or cast an instant or sorcery
        // spell.", and of two mana, "to foretell cards or cast spells that have foretell."
        if actions == ActionSet::FORETELL {
            let (cards, cast) = if several {
                let spells = self.noun(cast, Kind::Spell).plural(Kind::Spell);
                ("cards", format!(" or cast {spells}"))
            } else {
                ("a card from your hand", format!(" or cast {spell}"))
            };
            let cast = if spells { cast.as_str() } else { "" };
            return format!("Spend this mana only to foretell {cards}{cast}{rider}.");
        }
        // With one action, Oracle text speaks of the spells and of what it acts on in the
        // plural; in a list of three, of one each.
        if spells && unlock && turn {
            return format!(
                "Spend this mana only to cast {spell}, unlock a door, or turn a permanent face \
                 up{rider}."
            );
        }
        let morph = actions.contains(ActionSet::MORPH_COST);
        let manifest = actions.contains(ActionSet::MANIFEST_MANA_COST);
        let ways = ActionSet::MORPH_COST.union(ActionSet::MANIFEST_MANA_COST);
        if actions != ActionSet::NONE && ways.contains(actions) {
            // "Spend this mana only to cast a face-down creature spell, pay a mana cost to turn a
            // manifested creature face up, or pay a morph cost."
            let uses: Vec<_> = [
                (spells, format!("cast {spell}")),
                (
                    manifest,
                    "pay a mana cost to turn a manifested creature face up".to_owned(),
                ),
                (morph, "pay a morph cost".to_owned()),
            ]
            .into_iter()
            .filter_map(|(said, words)| said.then_some(words))
            .collect();
            let uses = super::super::words::list(&uses, "or");
            return format!("Spend this mana only to {uses}{rider}.");
        }
        let mut uses = Vec::new();
        if spells {
            let spells = self.noun(cast, Kind::Spell).plural(Kind::Spell);
            uses.push(format!("cast {spells}"));
        }
        if unlock {
            uses.push("unlock doors".to_owned());
        }
        if turn {
            uses.push("turn permanents face up".to_owned());
        }
        if actions.contains(ActionSet::TURN_CREATURE_FACE_UP) {
            uses.push("turn creatures face up".to_owned());
        }
        if actions.contains(ActionSet::FORETELL) {
            uses.push("foretell cards".to_owned());
        }
        if manifest {
            uses.push("pay mana costs to turn manifested creatures face up".to_owned());
        }
        if morph {
            uses.push("pay morph costs".to_owned());
        }
        format!(
            "Spend this mana only to {}{rider}.",
            super::super::words::list(&uses, "and")
        )
    }
}

/// Whether the text that adds the mana adds two or more: "Add {C}{C}", "add three mana", "add four
/// mana" or "add X mana in any combination of colors".
fn adds_several(made: &str) -> bool {
    made.split_once("dd ").is_some_and(|(_, what)| {
        let what = what.split('.').next().unwrap_or(what);
        what.contains("}{")
            || [
                "two mana",
                "three mana",
                "four mana",
                "X mana in any combination",
            ]
            .iter()
            .any(|several| what.starts_with(several))
    })
}

/// The words for mana restricted to casting from one place that Oracle text names whole.
fn spent_from_a_place(
    restriction: &ManaRestriction,
    spell: &str,
    rider: &str,
    made: &str,
) -> Option<String> {
    // Mana made two or more at a time may pay for several spells.
    let spells = ["a spell", "spells"][usize::from(adds_several(made))];
    let said = if restriction.from == ZoneSet::OUTSIDE_HAND {
        // "Spend this mana only to cast a spell from anywhere other than your hand."
        format!("{spell} from anywhere other than your hand")
    } else if restriction.from == ZoneSet::of(Zone::Graveyard)
        && restriction.cast == Filter::Owned(&Players::You)
    {
        // A card in your graveyard is one you own (CR 404.1).
        format!("{spells} from your graveyard")
    } else if restriction.from == ZoneSet::of(Zone::Graveyard) && restriction.cast == Filter::Any {
        format!("{spells} from a graveyard")
    } else if restriction.from == ZoneSet::of(Zone::Graveyard)
        && restriction.cast == Filter::HasFlashback
    {
        // Mana made two at a time, which Oracle still says of one graveyard.
        "spells with flashback from a graveyard".to_owned()
    } else {
        return None;
    };
    Some(format!("Spend this mana only to cast {said}{rider}."))
}

/// What [`Ctx::spend_only`] adds to "Spend this mana only ..." about the spell paid for.
fn also_to_the_spell(rider: Option<Rider>) -> &'static str {
    match rider {
        Some(Rider::Rule(&RuleChange {
            what: Governed::Counter(_),
            when: When::Never,
            ..
        })) => ", and that spell can't be countered",
        Some(Rider::Rule(_)) => ", and that spell is changed",
        Some(
            Rider::RuleFor { .. }
            | Rider::Gains { .. }
            | Rider::Triggers { .. }
            | Rider::TriggersThisTurn { .. }
            | Rider::WheneverCast { .. }
            | Rider::CopyPaidAction { .. }
            | Rider::OfferExileOnResolution { .. }
            | Rider::EntersWithCounters { .. }
            | Rider::EntersWithCountersBy { .. },
        )
        | None => "",
    }
}

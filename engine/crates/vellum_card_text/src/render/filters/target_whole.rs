//! The targets named by one phrase of their own: players with permanents, abilities with
//! spells, and cards or permanents of several zones.

use super::super::Ctx;
use super::super::words::number;
use super::target::{how_many, opponent_or_theirs};
use super::{Filter, Kind, TargetKind, TargetSpec, Zone, list};
use crate::{PerPlayer, Types};

impl Ctx {
    /// The phrases that are worded whole, apart from a noun for the filter.
    pub(super) fn whole_phrase(&mut self, spec: TargetSpec) -> Option<String> {
        // Which cost gives the spell the target is said where the effect asks for it.
        let spec = TargetSpec {
            if_paid: None,
            unless_paid: None,
            ..spec
        };
        if spec == TargetSpec::any_target() {
            return Some("any target".to_owned());
        }
        if spec == TargetSpec::any_target_of_opponents_choice() {
            return Some("any target of an opponent's choice".to_owned());
        }
        if spec == TargetSpec::any_target_dealt_damage() {
            return Some("any target that was dealt damage this turn".to_owned());
        }
        // "Any target other than that permanent": Toralf, God of Fury's.
        if spec == TargetSpec::any_target().other_than_that() {
            let that = self.objects(crate::Objects::TriggeredOn);
            return Some(format!("any target other than {that}"));
        }
        // "Any other target": any target but the ability's source (Screaming Nemesis), or but
        // what an earlier target of the spell chose (Bond of Passion).
        // So is one that is not what the source is attached to ("enchanted creature deals
        // damage ... to any other target").
        if spec == TargetSpec::any_target().other()
            || spec == TargetSpec::any_target().distinct()
            || spec.kind == TargetKind::PermanentOrPlayer && spec.filter.excludes_attached_host()
        {
            return Some("any other target".to_owned());
        }
        // "Any target that isn't a Dinosaur", which every player is too.
        if let Filter::All([any, Filter::Not(but)]) = spec.filter
            && *any == TargetSpec::any_target().filter
            && spec
                == (TargetSpec {
                    filter: spec.filter,
                    ..TargetSpec::any_target()
                })
        {
            let but = self
                .noun(**but, Kind::Permanent)
                .indefinite(Kind::Permanent);
            return Some(format!("any target that isn't {but}"));
        }
        // "Any target" without battles (see CR 115.4).
        let creature_or_planeswalker = crate::Types::CREATURE.union(crate::Types::PLANESWALKER);
        if spec
            == TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(creature_or_planeswalker),
            )
        {
            return Some("target creature, planeswalker, or player".to_owned());
        }
        // "Target opponent, creature an opponent controls, or planeswalker an opponent controls".
        if spec.kind == TargetKind::PermanentOrOpponent
            && spec.count == 1
            && !spec.optional
            && let Some(text) = opponent_or_theirs(spec.filter)
        {
            return Some(text);
        }
        // "Up to two other targets": any targets, so no noun for the filter, which would
        // leave out players (CR 115.4).
        if spec.count > 1 && spec == TargetSpec::any_target().distinct().range(0, spec.count) {
            return Some(format!("up to {} other targets", number(spec.count)));
        }
        // "Each of up to three targets": several of any target.
        if spec.several()
            && spec.per == PerPlayer::No
            && (TargetSpec {
                count: 1,
                optional: false,
                exactly_x: false,
                minimum: TargetSpec::any_target().minimum,
                ..spec
            }) == TargetSpec::any_target()
        {
            return Some(format!("{}targets", how_many(spec)));
        }
        if let Some(said) = self.player_or_permanents(spec) {
            return Some(said);
        }
        if let Some(said) = super::adventure::target_in_exile(spec) {
            return Some(said);
        }
        if let Some(listed) = spells_or_triggered_ability(spec) {
            return Some(format!("target {listed}"));
        }
        self.abilities_or_spell(spec)
    }

    /// "Target player, planeswalker, or Sliver creature": a player, a planeswalker or a
    /// permanent of another kind, the player first. A subtype stands before its card type.
    pub(super) fn player_or_permanents(&mut self, spec: TargetSpec) -> Option<String> {
        let Filter::AnyOf(branches) = spec.filter else {
            return None;
        };
        if spec != TargetSpec::one(TargetKind::PermanentOrPlayer, spec.filter)
            || !branches.contains(&Filter::Types(Types::PLANESWALKER))
        {
            return None;
        }
        let kind = Kind::Permanent;
        let mut named = vec!["player".to_owned()];
        for &branch in branches {
            let noun = match branch {
                Filter::All(&[subtype @ Filter::SubtypeWord(_), types @ Filter::Types(_)]) => {
                    let mut noun = self.noun(types, kind);
                    self.add(&mut noun, subtype, kind);
                    noun
                }
                other => self.noun(other, kind),
            };
            named.push(noun.singular(kind));
        }
        Some(format!("target {}", list(&named, "or")))
    }

    /// "Target activated ability, triggered ability, or noncreature spell": a filter that
    /// says which spells follows the abilities. What a spell targets is asked of an ability too,
    /// so that filter follows both: "target spell or ability that targets only a single
    /// permanent or player".
    pub(super) fn abilities_or_spell(&mut self, spec: TargetSpec) -> Option<String> {
        if spec.kind != TargetKind::SpellOrAbility
            || matches!(spec.filter, Filter::Any | Filter::Whose(_))
            || spec.several()
        {
            return None;
        }
        // "Target spell or ability an opponent controls that targets a land you control".
        if let Filter::All(
            &[
                Filter::Whose(&crate::Players::EachOpponent),
                Filter::Targets { what, only },
            ],
        ) = spec.filter
        {
            let aimed = self.targeted_by_spell(*what, only);
            return Some(format!(
                "target spell or ability an opponent controls that targets {aimed}"
            ));
        }
        if let Filter::Targets { what, only } = spec.filter {
            let aimed = self.targeted_by_spell(*what, only);
            return Some(format!("target spell or ability that targets {aimed}"));
        }
        let spell = self.noun(spec.filter, Kind::Spell).singular(Kind::Spell);
        Some(format!(
            "target activated ability, triggered ability, or {spell}"
        ))
    }

    /// "Instant or sorcery card from your graveyard or exiled card with flashback you own": a
    /// filter of two branches, each naming its zone ([`Filter::InZone`]).
    pub(super) fn graveyard_or_exiled(&mut self, spec: TargetSpec) -> String {
        let (graveyard, exiled) =
            zone_branches(spec.filter).expect("a graveyard-or-exile target names both zones");
        let kind = Kind::Card(None);
        let graveyard = self.noun(graveyard, kind).singular(kind);
        let exiled = self.noun(exiled, kind).singular(kind);
        format!("target {graveyard} from your graveyard or exiled {exiled} you own")
    }

    /// "Up to X other target creatures from the battlefield and/or creature cards from
    /// graveyards", or of one target "another target creature or creature card from a graveyard".
    pub(super) fn permanent_or_graveyard(&mut self, spec: TargetSpec) -> String {
        let card = Kind::Card(None);
        let permanent = self.noun(spec.filter, Kind::Permanent);
        let buried = self.noun(spec.filter, card);
        let count = how_many(spec);
        if spec.several() {
            let other = if spec.other { "other " } else { "" };
            return format!(
                "{count}{other}target {} from the battlefield and/or {} from graveyards",
                permanent.plural(Kind::Permanent),
                buried.plural(card)
            );
        }
        let other = match (spec.other, spec.optional) {
            (true, false) => "another ",
            (true, true) => "other ",
            (false, _) => "",
        };
        format!(
            "{count}{other}target {} or {} from a graveyard",
            permanent.singular(Kind::Permanent),
            buried.singular(card)
        )
    }

    /// "Target nonland permanent or suspended card".
    pub(super) fn permanent_or_exiled(&mut self, spec: TargetSpec) -> String {
        let (permanents, cards) =
            on_battlefield_or_exiled(spec.filter).expect("the filter says what each zone's are");
        let card = Kind::Card(None);
        let permanent = self.noun(permanents, Kind::Permanent);
        let exiled = self.noun(cards, card);
        format!(
            "{}target {} or {}",
            how_many(spec),
            permanent.singular(Kind::Permanent),
            exiled.singular(card)
        )
    }

    /// "Target spell, nonland permanent, or card in a graveyard": one filter for all three,
    /// which lets every card in a graveyard be chosen.
    pub(super) fn any_of_three_zones(&mut self, spec: TargetSpec) -> String {
        let permanents = match spec.filter {
            Filter::AnyOf([Filter::InZone(Zone::Graveyard), permanents]) => *permanents,
            filter => filter,
        };
        let permanent = self
            .noun(permanents, Kind::Permanent)
            .singular(Kind::Permanent);
        format!("target spell, {permanent}, or card in a graveyard")
    }
}

/// What a graveyard-or-exile target asks of the card in each zone: the two filters of
/// `Filter::All(&[Filter::Owned(you), Filter::AnyOf(&[graveyard, exiled])])`, where each branch
/// is `Filter::All(&[Filter::InZone(zone), what])`.
fn zone_branches(filter: Filter) -> Option<(Filter, Filter)> {
    let Filter::All(
        [
            Filter::Owned(crate::effect::Players::You),
            Filter::AnyOf([graveyard, exiled]),
        ],
    ) = filter
    else {
        return None;
    };
    let within = |branch: &Filter, zone: Zone| {
        if let Filter::All([Filter::InZone(named), what]) = *branch
            && *named == zone
        {
            Some(*what)
        } else {
            None
        }
    };
    Some((
        within(graveyard, Zone::Graveyard)?,
        within(exiled, Zone::Exile)?,
    ))
}

/// What a filter read of permanents and of cards in exile asks of each: the two filters of
/// `Filter::AnyOf(&[permanents, exiled])`, where the first is `Filter::InZone(Zone::Battlefield)`,
/// alone or before what it asks of the permanents.
pub(in crate::render) fn on_battlefield_or_exiled(filter: Filter) -> Option<(Filter, Filter)> {
    let Filter::AnyOf(&[permanents, exiled]) = filter else {
        return None;
    };
    let permanents = match permanents {
        Filter::InZone(Zone::Battlefield) => Filter::Any,
        Filter::All(&[Filter::InZone(Zone::Battlefield), what]) => what,
        _ => return None,
    };
    Some((permanents, exiled))
}

/// "Instant spell, sorcery spell, or triggered ability": what one target of a spell of several
/// card types or a triggered ability may be. A filter that names one kind of spell follows the
/// ability instead, "triggered ability or colorless spell".
fn spells_or_triggered_ability(spec: TargetSpec) -> Option<String> {
    let Filter::Types(types) = spec.filter else {
        return None;
    };
    let mut kinds = crate::render::words::types(types);
    if spec != TargetSpec::one(TargetKind::SpellOrTriggeredAbility, spec.filter) || kinds.len() < 2
    {
        return None;
    }
    for kind in &mut kinds {
        kind.push_str(" spell");
    }
    kinds.push("triggered ability".to_owned());
    Some(list(&kinds, "or"))
}

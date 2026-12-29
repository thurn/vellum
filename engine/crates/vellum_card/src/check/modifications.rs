//! What the card table refuses of a continuous effect's modifications: those of a resolving
//! effect, and those every continuous effect checks.

use super::{Checked, LayerSpec, Malformed, Scope, both};
use crate::Amount;
use crate::HandSize;
use crate::Keywords;
use crate::continuous::{
    Duration, Governed, MODIFY_PARTS, ManaChange, Modification, RuleChange, SpellCost, When,
};
use crate::effect::Comparison;
use crate::effect::{Objects, Players, Recipients};
use crate::filter::{Filter, Stat, StatValue};
use crate::ids::Zone;

/// Whether the engine can count the spells a [`Governed::SpellCap`] caps: every spell, which
/// `Count::SpellsCast` counts, noncreature spells at one, which `TurnFlag::NoncreatureSpellCast`
/// notes, or spells without a card type, or with or without a subtype, which
/// `Tallies::counted_casts` counts.
const fn spell_cap_counted(spells: &Filter) -> bool {
    matches!(
        spells,
        Filter::Any
            | Filter::Not(Filter::Types(_) | Filter::SubtypeWord(_))
            | Filter::SubtypeWord(_)
    )
}

/// Whether an effect may take `subtype` from an object: not a creature type, which an object with
/// every creature type has without its being listed, nor a land type, which carries abilities.
const fn removed_subtype(subtype: crate::Subtype) -> Checked {
    let kept = crate::Types::CREATURE.union(crate::Types::KINDRED);
    if subtype.card_type().0 & kept.union(crate::Types::LAND).0 != 0 {
        return Err(Malformed::NotYet("the loss of one creature or land type"));
    }
    Ok(())
}

impl Scope<'_> {
    /// Filters for rules that read a spell on the stack or as a player proposes casting it.
    pub(super) const fn rule_filter(self) -> Checked {
        if let Some(change) = self.ability.changes_mana() {
            if !change.adds_what_it_asks() {
                return Err(Malformed::ManaChange);
            }
            return match change {
                ManaChange::ReplaceIfAtLeast { tapped, .. }
                | ManaChange::ReplaceWithChosen { tapped, .. }
                | ManaChange::ReplaceTypeColorless { tapped }
                | ManaChange::AddsChosenColor { source: tapped }
                | ManaChange::AddsWhenTappedForChosenColor { tapped } => self.filter(tapped),
                ManaChange::Adds {
                    added: crate::Added::AnyColor(0),
                    ..
                } => Err(Malformed::ManaChange),
                ManaChange::Adds {
                    added: crate::Added::TypeProducedPerNamesake(filter),
                    ..
                } => self.filter(filter),
                ManaChange::Adds {
                    added: crate::Added::Counted(_, amount),
                    ..
                } => self.amount(amount),
                ManaChange::Adds { .. } | ManaChange::Multiplies { .. } => Ok(()),
            };
        }
        match self.ability.rule() {
            Some(rule) => self.rule(rule),
            None => Ok(()),
        }
    }

    /// A maximum hand size is changed as usual, never forbidden. "Seven minus [amount]"
    /// ([`HandSize::SevenMinus`]) and "equal to [amount]" ([`HandSize::SetTo`]) are read each
    /// time the size is asked for, so they need the
    /// permanent of a static ability to count for, and an amount that no resolution holds.
    const fn hand_size(self, size: HandSize, when: When) -> Checked {
        if !matches!(when, When::AsUsual) {
            return Err(Malformed::Rules);
        }
        let (HandSize::SevenMinus(amount) | HandSize::SetTo(amount)) = size else {
            return Ok(());
        };
        if !matches!(self.ability.kind(), crate::AbilityKind::Static) || amount.needs_a_resolution()
        {
            return Err(Malformed::NotYet(
                "a hand size counted outside a static ability",
            ));
        }
        self.amount(amount)
    }

    #[allow(clippy::too_many_lines)] // One check per kind of rule a card may change.
    pub(super) const fn rule(self, rule: &RuleChange) -> Checked {
        if !super::valid_rule(Some(rule)) || !given_costs::pays_supported_parts(rule) {
            return Err(Malformed::Rules);
        }
        // The rule is read with no resolution once it has begun.
        if let Some(Objects::All { filter, .. }) = rule.what.about()
            && filter.attacks_a_player_an_ability_finds()
        {
            return Err(super::scope::FOUND_BY_A_RESOLUTION);
        }
        // "You may choose not to untap this artifact during your untap step" is the one
        // choice a player may make not to follow a rule: of the permanent itself.
        if matches!(rule.when, When::Optionally)
            && !matches!(rule.what, Governed::UntapInUntapStep(Objects::This))
        {
            return Err(Malformed::Rules);
        }
        // A kind of spell that is permitted as usual changes nothing: only the mark for a next
        // spell names one so ([`crate::NextSpellFlash`], [`crate::effect::storm_spells`]), and it is checked apart.
        if matches!(rule.what, Governed::CastSpells(_)) && matches!(rule.when, When::AsUsual) {
            return Err(Malformed::Rules);
        }
        if let Err(malformed) = changes_spell(rule.what) {
            return Err(malformed);
        }
        if let Governed::MaximumHandSize(size) = rule.what {
            return self.hand_size(size, rule.when);
        }
        // "An additional creature each combat for each Equipment attached to this creature" is
        // counted anew at each declaration, so it needs a permanent that says it then.
        if let Governed::BlockAdditionalAmount(_, amount) = rule.what {
            return if matches!(self.ability.kind(), crate::AbilityKind::Static)
                && !amount.needs_a_resolution()
            {
                self.amount(amount)
            } else {
                Err(Malformed::NotYet(
                    "a number of additional blocks counted outside a static ability",
                ))
            };
        }
        if let Governed::PlayerProtection(protection) = rule.what {
            return self.player_protection(&protection, rule.when);
        }
        if self.limits_nothing(rule.what) || unlock_cost_of_a_spell(rule.what) {
            return Err(Malformed::Rules);
        }
        // "with mana value X or less, where X is the number of time counters on this": the
        // reader counts them on each permanent that offers the cost.
        if let Governed::AlternativeCost {
            spells:
                Filter::Stat {
                    stat: Stat::ManaValue,
                    cmp: Comparison::AtMost,
                    value: StatValue::Amount(Amount::Counters(Objects::This, _)),
                },
            cost: Some(_),
            nth: None,
            ..
        } = rule.what
            && matches!(self.ability.kind(), crate::AbilityKind::Static)
        {
            return Ok(());
        }
        // Only a resolving effect can count from when it begins, and it keeps one player's total.
        if matches!(rule.what, Governed::MoreSpellsThisTurn(_)) {
            let started = !matches!(self.ability.kind(), crate::AbilityKind::Static);
            return if started && matches!(rule.players, crate::Players::You) {
                Ok(())
            } else {
                Err(Malformed::Rules)
            };
        }
        if let Governed::CantAttackMatchingPlaneswalkers { attackers, .. } = rule.what {
            return self.players(&attackers);
        }
        if let Governed::AttackPlayer(attacked) = rule.what {
            return self.players(&attacked);
        }
        if let Governed::SpellCap { spells, .. } = rule.what {
            return if spell_cap_counted(&spells) {
                self.filter(&spells)
            } else {
                Err(Malformed::SpellCap)
            };
        }
        if let Some(objects) = rule.what.objects_it_must_have() {
            return self.objects(objects);
        }
        if let Governed::BlockedBy { by, .. } = rule.what {
            return self.blocked_by(by);
        }
        if let Governed::ReachAgainst(_, attackers) = rule.what {
            return self.filter(attackers);
        }
        if let Governed::AttackCostPart { cost, .. } = rule.what {
            return self.cost_to_attack(cost);
        }
        if let Governed::Counter(Objects::All {
            zone: Zone::Stack,
            filter,
        })
        | Governed::UntapAtMost {
            permanents: filter, ..
        }
        | Governed::EnteringCausesNoTriggers(filter)
        | Governed::DyingCausesNoTriggers(filter) = rule.what
        {
            return self.filter(&filter);
        }
        if let Governed::EnteringCausesNoTriggersOf { entering, sources } = rule.what {
            return super::both(self.filter(&entering), self.filter(&sources));
        }
        // The spells of a turn are counted from the first, by the filter alone: before one is
        // cast, nothing it targets is known.
        if let Governed::SpellCosts {
            spells,
            nth: Some(nth),
            ..
        }
        | Governed::AlternativeCost {
            spells,
            nth: Some(nth),
            ..
        } = rule.what
            && (nth == 0 || spells.reads_spell_targets())
        {
            return Err(Malformed::Rules);
        }
        if let Governed::TriggersAgain { .. } = rule.what {
            return self.triggers_again(rule.what);
        }
        if let Some((cost, by)) = rule.what.ability_cost()
            && !cost.is_one_change(by)
        {
            return Err(Malformed::Rules);
        }
        // Strive's increase is a spell's own: its static ability works only on the stack.
        if let Governed::SpellCosts {
            spells,
            change: SpellCost::PerExtraTarget(_),
            ..
        } = rule.what
        {
            let zones = self.ability.zones();
            return if matches!(self.ability.kind(), crate::AbilityKind::Static)
                && zones.contains(Zone::Stack)
                && crate::ZoneSet::STACK.includes(zones)
                && matches!(spells, Filter::Any)
                && matches!(rule.players, crate::Players::You)
            {
                Ok(())
            } else {
                Err(Malformed::Strive)
            };
        }
        if !self.per_target_checked(rule.what) || !self.target_controller_checked(rule.what) {
            return Err(Malformed::Rules);
        }
        if !self.target_life_checked(rule.what) {
            return Err(Malformed::TargetLife);
        }
        // What a target takes off is found before the spell's own symbols are looked at, so it can't
        // tell how much a reduction of colored mana alone is worth.
        if let Governed::SpellCosts { spells, change, .. } = rule.what
            && (!change.takes_its_symbols()
                || (matches!(change, SpellCost::LessColoredMana(_))
                    && spells.reads_spell_targets()))
        {
            return Err(Malformed::ReductionSymbols);
        }
        if let Some(checked) = self.counted_spell_cost(rule.what) {
            return checked;
        }
        if let Governed::SpellCosts { spells, change, .. } = rule.what
            && let Some(condition) = change.target_controller_condition()
        {
            return both(self.spell_filter(&spells), self.condition(condition));
        }
        if let Some(compared) = self.compared_group(rule) {
            return compared;
        }
        if let Governed::CastSpells(filter) = rule.what
            && matches!(rule.when, When::Never)
        {
            // Read as the effect begins, so only a triggered ability has the spell to read.
            if filter.is_mana_value_of_that_spell() {
                return self.amount(&Amount::ManaValue(Objects::TriggeredOn));
            }
            return self.check_cast_limits(&filter);
        }
        Ok(())
    }

    /// Whether `what` is a limit with nothing to limit. "Can't untap more than no lands" is that
    /// they don't untap ([`Governed::UntapInUntapStep`]), and the untap step asks for at least
    /// one. A permission for one cast each turn is a static ability's: a cast uses up that of the
    /// permanent with the ability, and a resolved effect has no permanent.
    const fn limits_nothing(self, what: Governed) -> bool {
        matches!(what, Governed::UntapAtMost { limit: 0, .. })
            || (matches!(
                what,
                Governed::CastFromLibraryTopOnceEachTurn { .. }
                    | Governed::PlayFromExileOnceEachTurn { .. }
            ) && !matches!(self.ability.kind(), crate::AbilityKind::Static))
    }

    const fn check_cast_limits(self, filter: &Filter) -> Checked {
        if let Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::MoreThan,
            value: StatValue::Amount(amount),
        } = filter
        {
            return Scope {
                for_a_player: true,
                ..self
            }
            .amount(amount);
        }
        // Nothing reads any other amount of a spell yet to be cast.
        if let Filter::Stat {
            value: value @ StatValue::Amount(_),
            ..
        } = filter
        {
            return Err(Malformed::StatValue(*value));
        }
        if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
            if filter.stat_values() > 1 {
                return Err(Malformed::TwoStatValues);
            }
            let mut i = 0;
            while i < filters.len() {
                if let Err(malformed) = self.check_cast_limits(&filters[i]) {
                    return Err(malformed);
                }
                i += 1;
            }
        }
        Ok(())
    }

    /// "Becomes that color": after the mana of a mana ability whose player names one kind for all of
    /// it.
    const fn color_of_mana(self) -> Checked {
        if self.ability.reads_color_of_mana() && self.ability.product().len() == 1 {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "the color of the mana produced, except after the mana of a mana ability",
            ))
        }
    }

    /// The parts of a resolving effect: at least one, each checked.
    #[allow(clippy::too_many_lines, reason = "one arm per modification")]
    pub(super) const fn resolved_modifications(
        self,
        objects: &Objects,
        modifications: &[Modification],
    ) -> Checked {
        let mut checked = match modifications.len() {
            0 => Err(Malformed::NoModification),
            n if n > MODIFY_PARTS => Err(Malformed::Parts),
            _ => super::flanking::grant(self.face, modifications),
        };
        let mut i = 0;
        while i < modifications.len() {
            let part = match modifications[i] {
                // The value is chosen as the effect begins, or was earlier in the resolution.
                Modification::Chosen {
                    kind:
                        crate::ChosenKind::Color
                        | crate::ChosenKind::CreatureType
                        | crate::ChosenKind::BasicLandType,
                    ..
                }
                | Modification::HexproofFromChosenColor => Ok(()),
                Modification::Chosen { .. } => Err(Malformed::ChosenColor),
                Modification::ColorOfManaProduced => self.color_of_mana(),
                // "This card's other abilities" are the face's grants, all but its last
                // ability, and its keywords. Each is a part of the effect.
                Modification::GrantOthers
                    if self.face.grants.len() + 1 == self.face.abilities.len()
                        && self.face.grants.len() + modifications.len() <= MODIFY_PARTS =>
                {
                    Ok(())
                }
                Modification::GrantOthers => Err(Malformed::GrantOthers),
                Modification::CopyEntryChoice => Err(Malformed::EntryChoice),
                Modification::HexproofFromOwnColors => Err(Malformed::NotYet(
                    "a resolving effect that gives hexproof from each permanent's own colors",
                )),
                Modification::ReadColorWordsAsChosen => Err(Malformed::ColorWordsAsChosen),
                // "Double" and "triple" of the power, the toughness or both.
                Modification::MultiplyPt {
                    factor: 2 | 3,
                    power,
                    toughness,
                } if power || toughness => Ok(()),
                Modification::MultiplyPt { .. } => Err(Malformed::MultiplyPt),
                // "It loses [an ability of its own]": of the face of the permanent it is on.
                Modification::LoseAbility(ability)
                    if matches!(objects, Objects::This)
                        && ability.index() < self.face.abilities.len() =>
                {
                    Ok(())
                }
                Modification::LoseAbility(_) => Err(Malformed::Lost),
                // The player who gains control is named as the effect begins.
                Modification::ControlBy(player) => self.players(player),
                // An object has a name to set, never none.
                Modification::SetName(name) if name.is_empty() => Err(Malformed::NameOrControl),
                Modification::SetName(_) => Ok(()),
                Modification::AddProtection(protection) => self.resolved_protection(&protection),
                Modification::BorrowKeywords { keywords, from } => {
                    self.borrowed_at_once(Some(keywords), from)
                }
                Modification::BorrowProtection(from) => self.borrowed_at_once(None, from),
                Modification::RemoveSubtype(subtype) => removed_subtype(subtype),
                Modification::GrantBeamMeUp { .. }
                | Modification::GrantMiracle(_)
                | Modification::GrantMiracleReduced(_)
                | Modification::GrantEncoreForManaValue => Err(Malformed::NotYet(
                    "granting beam me up, miracle or encore in a resolving effect",
                )),
                Modification::Control
                | Modification::GrantJumpStart
                | Modification::AddTypes(_)
                | Modification::AddSupertypes(_)
                | Modification::RemoveSupertypes(_)
                | Modification::RemoveTypes(_)
                | Modification::SetTypes(_)
                | Modification::AddSubtypeWord(_)
                | Modification::SetSubtypeWord(_)
                | Modification::SetLandTypeWords(_)
                | Modification::AddKeywords(_)
                | Modification::Grant(_)
                | Modification::DefinePt { .. }
                | Modification::ModifyPt(..)
                | Modification::ModifyPtLarge(..)
                | Modification::ModifyPtBy { .. }
                | Modification::LoseAllAbilities
                | Modification::LoseNonManaAbilities
                | Modification::LoseCreatureTypes
                | Modification::LoseLandTypes
                | Modification::LoseKeywords(_)
                | Modification::LoseProtectionFrom(_)
                | Modification::LoseProtection
                | Modification::LoseWard
                | Modification::CantHaveKeywords(_)
                | Modification::SetColorWords(_)
                | Modification::AddColorWords(_)
                | Modification::SetBasePt(..)
                | Modification::SwitchPt
                | Modification::GrantEscape
                | Modification::GrantRetrace
                | Modification::GrantDredge(_)
                | Modification::GrantMayhem
                | Modification::AddEveryBasicLandType
                | Modification::AddEveryNonbasicLandType
                | Modification::AddEveryLandType
                | Modification::GrantFlashback { .. }
                | Modification::GrantToCards(_)
                | Modification::SetBasePower(_)
                | Modification::SetBaseToughness(_)
                | Modification::AddEveryCreatureType
                | Modification::CopyCreatureTypesFrom(_) => self.modification(&modifications[i]),
                Modification::Lend(lent) => self.resolved_loan(objects, lent),
            };
            checked = both(checked, part);
            i += 1;
        }
        checked
    }

    /// Whether the ability an effect gives a card ([`crate::Effect::GrantCardAbility`]) is one of
    /// the face's grants and an activated ability of a card in a graveyard, which is the one kind
    /// the engine offers there.
    pub(super) const fn card_grant(self, grant: &crate::effect::CardGrant) -> Checked {
        self.given_to_cards(grant.grant, crate::ZoneSet::GRAVEYARD)
    }

    /// [`Scope::card_grant`] of the ability `grant` names, which a static ability may give cards
    /// too ([`Modification::GrantToCards`]), for an ability that works only in `zone`.
    const fn given_to_cards(self, grant: crate::GrantIx, zone: crate::ZoneSet) -> Checked {
        let index = grant.index();
        if index >= self.face.grants.len() {
            return Err(Malformed::NotYet(CARD_GRANT));
        }
        let ability = &self.face.grants[index];
        let zones = ability.zones();
        if matches!(ability.kind(), crate::AbilityKind::Activated)
            && zones.includes(zone)
            && zone.includes(zones)
        {
            Ok(())
        } else {
            Err(Malformed::NotYet(CARD_GRANT))
        }
    }

    /// Whether `grant` names an ability that a static ability may give spells: one of the face's
    /// grants that works only on the stack and triggers as its spell is cast, as cascade does.
    pub(super) const fn given_to_spells(self, grant: crate::GrantIx) -> bool {
        let index = grant.index();
        if index >= self.face.grants.len() {
            return false;
        }
        let ability = &self.face.grants[index];
        let zones = ability.zones();
        let Some(trigger) = ability.trigger() else {
            return false;
        };
        zones.includes(crate::ZoneSet::STACK)
            && crate::ZoneSet::STACK.includes(zones)
            && matches!(trigger.event, crate::TriggerEvent::Casts)
            && matches!(trigger.subject, crate::Subject::This)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "one exhaustive match, an arm per modification"
    )]
    pub(super) const fn modification(self, modification: &Modification) -> Checked {
        match modification {
            Modification::Grant(grant) if grant.index() >= self.face.grants.len() => {
                Err(Malformed::Grant)
            }
            // Only a resolving effect says it (`resolved_modifications`).
            Modification::GrantOthers => Err(Malformed::GrantOthers),
            // `layer` admits it where it belongs.
            Modification::CopyEntryChoice => Err(Malformed::EntryChoice),
            Modification::MultiplyPt { .. } => Err(Malformed::MultiplyPt),
            Modification::ReadColorWordsAsChosen => Err(Malformed::ColorWordsAsChosen),
            // A definition of neither number does nothing.
            Modification::DefinePt {
                power: None,
                toughness: None,
            } => Err(Malformed::NoModification),
            Modification::DefinePt {
                power: Some(amount),
                toughness: None,
            }
            | Modification::DefinePt {
                power: None,
                toughness: Some(amount),
            } => self.amount(amount),
            Modification::DefinePt {
                power: Some(power),
                toughness: Some(toughness),
            }
            | Modification::SetBasePt(power, toughness)
            | Modification::ModifyPtBy {
                power, toughness, ..
            } => both(self.amount(power), self.amount(toughness)),
            Modification::SetBasePower(amount) | Modification::SetBaseToughness(amount) => {
                self.amount(amount)
            }
            // Only a resolving effect names the player who gains control, and the layers read no
            // name: `resolved_modifications` and `layer` admit each where it belongs.
            Modification::ControlBy(_) | Modification::SetName(_) => Err(Malformed::NameOrControl),
            // A resolving effect names it only of its own permanent (`resolved_modifications`).
            Modification::LoseAbility(_) => Err(Malformed::Lost),
            Modification::AddProtection(protection) => self.static_protection(protection),
            Modification::LoseKeywords(keywords) | Modification::CantHaveKeywords(keywords)
                if keywords.is_empty() || keywords.0 & Keywords::INTRINSIC_MANA.0 != 0 =>
            {
                Err(Malformed::LostKeywords)
            }
            Modification::Lend(lent) => match &lent.from {
                crate::LentFrom::ChosenPermanent | crate::LentFrom::Battlefield(_)
                    if lent.which.triggered() =>
                {
                    Err(Malformed::NotYet(
                        "triggered abilities lent from permanents on the battlefield",
                    ))
                }
                crate::LentFrom::LibraryTop(_) if lent.which.triggered() => Err(Malformed::NotYet(
                    "triggered abilities lent from the top of a library",
                )),
                crate::LentFrom::DelvePayment => Err(Malformed::NotYet(
                    "abilities lent by the cards delve exiled",
                )),
                crate::LentFrom::Carried => Err(Malformed::Carried),
                crate::LentFrom::Target(_) => Err(Malformed::NotYet(
                    "abilities a static ability lends from a target",
                )),
                crate::LentFrom::ExiledWithThis(filter)
                | crate::LentFrom::Graveyards(filter)
                | crate::LentFrom::Exile(filter)
                | crate::LentFrom::Battlefield(filter)
                | crate::LentFrom::LibraryTop(filter) => self.filter(filter),
                crate::LentFrom::ChosenPermanent | crate::LentFrom::LastChosen => Ok(()),
            },
            Modification::BorrowKeywords { keywords, from } => {
                if keywords.is_empty() || keywords.0 & Keywords::INTRINSIC_MANA.0 != 0 {
                    return Err(Malformed::LostKeywords);
                }
                if matches!(from, crate::LentFrom::DelvePayment) {
                    // The spell records these alone.
                    return if keywords.0 & !crate::LentFrom::DELVE_KEYWORDS.0 == 0 {
                        Ok(())
                    } else {
                        Err(Malformed::NotYet(
                            "another keyword of the cards delve exiled",
                        ))
                    };
                }
                self.borrowed_from(from)
            }
            Modification::BorrowProtection(from) => self.borrowed_from(from),
            Modification::LoseProtectionFrom(_)
                if matches!(self.ability.kind(), crate::AbilityKind::Static) =>
            {
                Err(Malformed::NotYet(
                    "a static ability that removes protection from some colors",
                ))
            }
            Modification::RemoveSubtype(subtype) => removed_subtype(*subtype),
            Modification::Control
            | Modification::AddTypes(_)
            | Modification::AddSupertypes(_)
            | Modification::RemoveSupertypes(_)
            | Modification::RemoveTypes(_)
            | Modification::SetTypes(_)
            | Modification::AddSubtypeWord(_)
            | Modification::SetSubtypeWord(_)
            | Modification::SetLandTypeWords(_)
            | Modification::AddKeywords(_)
            | Modification::Grant(_)
            | Modification::ModifyPt(..)
            | Modification::ModifyPtLarge(..)
            | Modification::LoseAllAbilities
            | Modification::LoseNonManaAbilities
            | Modification::LoseCreatureTypes
            | Modification::LoseLandTypes
            | Modification::LoseKeywords(_)
            | Modification::LoseProtectionFrom(_)
            | Modification::LoseProtection
            | Modification::LoseWard
            | Modification::CantHaveKeywords(_)
            | Modification::SetColorWords(_)
            | Modification::AddColorWords(_)
            | Modification::Chosen {
                kind:
                    crate::ChosenKind::Color
                    | crate::ChosenKind::BasicLandType
                    | crate::ChosenKind::CreatureType,
                ..
            }
            | Modification::SwitchPt
            | Modification::GrantEscape
            | Modification::GrantRetrace
            | Modification::GrantJumpStart
            | Modification::GrantEncoreForManaValue
            | Modification::GrantBeamMeUp { .. }
            | Modification::GrantMiracle(_)
            | Modification::GrantMiracleReduced(_)
            | Modification::GrantDredge(_)
            | Modification::GrantMayhem
            | Modification::AddEveryBasicLandType
            | Modification::AddEveryNonbasicLandType
            | Modification::AddEveryLandType
            | Modification::GrantFlashback { .. }
            | Modification::HexproofFromOwnColors
            | Modification::AddEveryCreatureType => Ok(()),
            Modification::CopyCreatureTypesFrom(of) => loans::creature_types(of),
            Modification::GrantToCards(grant) => {
                let in_hand = crate::ZoneSet::HAND;
                if self.given_to_cards(*grant, in_hand).is_ok() || self.given_to_spells(*grant) {
                    Ok(())
                } else {
                    self.given_to_cards(*grant, crate::ZoneSet::GRAVEYARD)
                }
            }
            Modification::Chosen { .. } => Err(Malformed::ChosenColor),
            Modification::ColorOfManaProduced => Err(Malformed::NotYet(
                "a static ability that reads the color of the mana an ability produced",
            )),
            Modification::HexproofFromChosenColor => Err(Malformed::NotYet(
                "a static ability that gives hexproof from the color chosen as its permanent entered",
            )),
        }
    }
}

/// Whether a static ability may set the name `name`. The state reads a name through the
/// permanents themselves ([`Modification::SetName`]), so one ability says it of its own
/// permanent or of what it is attached to, always.
pub(super) const fn names(layer: &LayerSpec, name: &str) -> Checked {
    if matches!(layer.affected, Objects::This | Objects::AttachedTo)
        && layer.condition.is_none()
        && !name.is_empty()
    {
        Ok(())
    } else {
        Err(Malformed::NameOrControl)
    }
}

/// Whether a static ability may make what it affects a copy of the permanent its own chose as it
/// entered ([`Modification::CopyEntryChoice`]): only an attachment, always, of what it is on.
pub(super) const fn copies_choice(layer: &LayerSpec) -> Checked {
    if matches!(layer.affected, Objects::AttachedTo) && layer.condition.is_none() {
        Ok(())
    } else {
        Err(Malformed::EntryChoice)
    }
}

impl Scope<'_> {
    /// Whether a static ability may say its permanent loses `ability`: only of itself, and only
    /// an ability its own face has.
    pub(super) const fn loses(self, layer: &LayerSpec, ability: crate::AbilityIx) -> Checked {
        if matches!(layer.affected, Objects::This) && ability.index() < self.face.abilities.len() {
            Ok(())
        } else {
            Err(Malformed::Lost)
        }
    }
}

mod damage;
mod given_costs;
mod loans;
mod triggers_again;
mod words;
pub(super) use words::reads_words_as_chosen;

/// Whether `filter` is of permanents, "a creature an opponent controls would die": every part of it
/// must hold, one is that the object is on the battlefield, where it has a controller, and the
/// others ask what it is and whether you or an opponent controls it.
pub(super) const fn about_a_permanent(filter: &crate::Filter) -> bool {
    let Filter::All(each) = filter else {
        return false;
    };
    let mut on_battlefield = false;
    let mut i = 0;
    while i < each.len() {
        if matches!(each[i], Filter::InZone(Zone::Battlefield)) {
            on_battlefield = true;
        } else if !matches!(each[i], Filter::Whose(Players::EachOpponent))
            && !about_the_object(&each[i], true)
        {
            return false;
        }
        i += 1;
    }
    on_battlefield
}

/// Whether `filter` asks only about what an object is, and whose it is where that is "yours":
/// owned by you, or for `permanents`, which have a controller, controlled by you.
pub(super) const fn about_the_object(filter: &crate::Filter, permanents: bool) -> bool {
    if permanents && matches!(filter, Filter::Whose(Players::You)) {
        return true;
    }
    if let Filter::Not(inner) = filter {
        return about_the_object(inner, permanents);
    }
    if let Filter::All(each) | Filter::AnyOf(each) = filter {
        let mut i = 0;
        while i < each.len() {
            if !about_the_object(&each[i], permanents) {
                return false;
            }
            i += 1;
        }
        return true;
    }
    matches!(
        filter,
        Filter::Any
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::Colored
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::Token
            | Filter::Named(_)
            | Filter::Owned(Players::You)
    )
}

/// Whether `matching` is of damage to "that player", or to them "or a permanent" of theirs.
const fn about_that_player(matching: &crate::DamageMatch) -> bool {
    matches!(
        matching.to,
        Some(
            Recipients::Players(Players::ThatPlayer)
                | Recipients::Both(
                    Players::ThatPlayer,
                    Objects::All {
                        zone: Zone::Battlefield,
                        filter: crate::Filter::Whose(&Players::ThatPlayer),
                    }
                )
        )
    )
}

/// Whether each of `choices` gives one keyword or protection from one color and there are two or
/// more to choose among ([`Malformed::KeywordChoice`]).
pub(super) const fn one_keyword_each(choices: &[crate::Modification]) -> Result<(), Malformed> {
    if choices.len() < 2 {
        return Err(Malformed::KeywordChoice);
    }
    let mut i = 0;
    while i < choices.len() {
        let one = matches!(
            choices[i],
            Modification::AddKeywords(set) if set.0.is_power_of_two()
        ) || matches!(
            choices[i],
            Modification::AddProtection(crate::Protection::ColorWords(colors)) if colors.is_one()
        );
        if !one {
            return Err(Malformed::KeywordChoice);
        }
        i += 1;
    }
    Ok(())
}

/// Why an effect can't give a card an ability ([`Scope::card_grant`]).
const CARD_GRANT: &str = "an ability given to a card that isn't one of the face's `.grants(...)` and activated from the graveyard alone, as `Ability::embalm_for_its_mana_cost(0)` is";

/// Whether what a permission to cast one spell says of it is something a spell can be changed to.
const fn changes_spell(what: Governed) -> Checked {
    if let Governed::CastOnceFromGraveyard { changed, .. } = what
        && !adds_types(changed)
    {
        return Err(Malformed::NotYet(
            "a spell cast once from a graveyard changed by other than added card types and subtypes",
        ));
    }
    Ok(())
}

/// Whether each of `modifications` adds card types or a subtype: what a permission to cast a
/// spell may make of the spell, which has no other changes while it is on the stack.
const fn adds_types(modifications: &[Modification]) -> bool {
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(
            modifications[i],
            Modification::AddTypes(_) | Modification::AddSubtypeWord(_)
        ) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `what` changes unlock costs by an amount read of a spell, which such a cost has none
/// of.
const fn unlock_cost_of_a_spell(what: Governed) -> bool {
    matches!(what, Governed::UnlockCosts(change)
        if !matches!(change, SpellCost::Less(_) | SpellCost::More(_)))
}

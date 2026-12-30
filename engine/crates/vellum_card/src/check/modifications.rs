//! What the card table refuses of a continuous effect's modifications: those of a resolving
//! effect, and those every continuous effect checks.

use super::{Checked, LayerSpec, Malformed, Scope, both};
use crate::Keywords;
use crate::continuous::{Duration, Governed, MODIFY_PARTS, ManaChange, Modification, SpellCost};
use crate::effect::{Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;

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
                // Only a static ability adds the names of all cards of a kind (`layer`).
                Modification::AllNames(_) => Err(Malformed::NameOrControl),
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
            Modification::ControlBy(_) | Modification::SetName(_) | Modification::AllNames(_) => {
                Err(Malformed::NameOrControl)
            }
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

/// Whether a static ability may add the names of all cards that `cards` accepts
/// ([`Modification::AllNames`]): of what [`names`] lets one name, and by what is printed on a card.
pub(super) const fn all_names(layer: &LayerSpec, cards: &Filter) -> Checked {
    if matches!(layer.affected, Objects::This | Objects::AttachedTo)
        && layer.condition.is_none()
        && cards.reads_printed_types()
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
mod rules;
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

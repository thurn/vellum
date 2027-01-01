//! The capabilities that keywords, keyword counters and protection give a game.
//!
//! Implements: none. Finds the mechanics a game's keywords can use.

use vellum_card::{CounterKind, Keywords, Lent, LentFrom, Modification, Protection};

use super::{Capabilities, Capability};

/// A counter can add a keyword that itself switches on a rules path, such as menace, and a
/// stun counter changes how its permanent untaps.
pub(super) fn counter_capabilities(kind: CounterKind) -> Capabilities {
    let stun = Capabilities::when(kind == CounterKind::Stun, Capability::Stun)
        | Capabilities::when(
            matches!(kind, CounterKind::Shield | CounterKind::Finality),
            Capability::CounterReplacements,
        )
        | Capabilities::when(
            kind == CounterKind::MinusOne,
            Capability::CounterAnnihilation,
        )
        | Capabilities::when(kind == CounterKind::Rad, Capability::Radiation)
        | Capabilities::when(kind == CounterKind::Rad, Capability::PlayerMarks)
        | Capabilities::when(kind == CounterKind::Hone, Capability::HoneCounters);
    if !kind.is_keyword() {
        return stun;
    }
    stun | Capability::KeywordCounters.bit()
        | Capability::LayerInputs.bit()
        | keyword_capabilities(kind.keywords())
}

/// The capabilities that come from a face's keyword abilities. Only what a granted keyword can't do
/// is added here: anything else goes in [`granted_keyword_capabilities`], or a game where the
/// keyword is only granted never applies it.
pub(super) fn keyword_capabilities(keywords: Keywords) -> Capabilities {
    let mut found = granted_keyword_capabilities(keywords);
    if keywords.color_definition().is_some() {
        found |= Capability::DefinesColor.bit();
    }
    // A face that prints read ahead asks as its own spell resolves (see CR 702.155b).
    if keywords.contains(Keywords::READ_AHEAD) {
        found |= Capability::ChoosesAsSpellResolves.bit();
    }
    found
}

pub(super) fn granted_keyword_capabilities(keywords: Keywords) -> Capabilities {
    let mut found = Capabilities::NONE;
    if keywords.intersects(
        Keywords::DELVE
            .union(Keywords::CONVOKE)
            .union(Keywords::IMPROVISE),
    ) {
        found |= Capability::PaysWithObjects.bit();
    }
    if keywords.contains(Keywords::BANDING) {
        found |= Capability::Banding.bit();
    }
    if keywords.contains(Keywords::ASCEND) {
        found |= Capability::Ascend.bit() | Capability::PlayerMarks.bit();
    }
    if keywords.contains(Keywords::STORIED) {
        found |= Capability::Storied.bit() | Capability::PlayerMarks.bit();
    }
    if keywords.contains(Keywords::SPACE_SCULPTOR) {
        found |= Capability::Sectors.bit();
    }
    if keywords.contains(Keywords::PHASING) {
        found |= Capability::Phasing.bit();
    }
    if keywords.contains(Keywords::SHADOW) {
        found |= Capability::Shadow.bit();
    }
    // Defender, fear, intimidate, skulk and horsemanship are checked as attackers and blockers
    // are declared, which this capability already sends through `combat/requirements`.
    if keywords.contains(Keywords::MENACE) || keywords.intersects(Keywords::DECLARATION_RULES) {
        found |= Capability::CombatRequirements.bit();
    }
    if keywords.contains(Keywords::DEATHTOUCH) {
        found |= Capability::Deathtouch.bit();
    }
    if keywords.contains(Keywords::LIFELINK) {
        found |= Capability::Lifelink.bit();
    }
    // Damage from a source with infect or wither puts -1/-1 counters on creatures, so the
    // pairs with +1/+1 counters are removed too; infect also gives players poison counters.
    if keywords.intersects(Keywords::DAMAGE_AS_COUNTERS) {
        found |= Capability::DamageKeywords.bit() | Capability::CounterAnnihilation.bit();
    }
    if keywords.contains(Keywords::INFECT) {
        found |= Capability::PlayerCounters.bit();
    }
    // A Saga with read ahead asks which chapter it starts on as it enters (see CR 702.155b), and
    // its chapter abilities read whether it entered this turn (see CR 702.155a).
    if keywords.contains(Keywords::READ_AHEAD) {
        found |= Capability::ReadAhead.bit()
            | Capability::ChoosesAsEnters.bit()
            | Capability::EnteredThisTurn.bit();
    }
    if keywords.contains(Keywords::TRAMPLE_OVER_PLANESWALKERS) {
        found |= Capability::TrampleOverPlaneswalkers.bit();
    }
    if keywords.contains(Keywords::SHROUD) {
        found |= Capability::Shroud.bit();
    }
    if keywords.contains(Keywords::HEXPROOF)
        || keywords.hexproof_from_quality()
        || keywords.contains(Keywords::UNTARGETABLE_BY_NONGREEN)
    {
        found |= Capability::Hexproof.bit();
    }
    found
}

/// What an effect that gives cards flashback for `cost`, a cost with colored mana, needs.
pub(super) fn flashback_for_mana(cost: vellum_card::ManaCost) -> Capabilities {
    Capability::GivesFlashbackForMana.bit()
        | Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian)
}

/// The capabilities for keyword grants, prohibitions, protection and lent abilities in a continuous
/// effect.
pub(super) fn keyword_grants(modifications: &[Modification]) -> Capabilities {
    modifications
        .iter()
        .fold(Capabilities::NONE, |found, modification| {
            if let Modification::AddKeywords(keywords) = modification {
                // A Saga that is given read ahead does not print it, so any permanent may ask.
                found
                    | granted_keyword_capabilities(*keywords)
                    | Capabilities::when(
                        keywords.contains(Keywords::READ_AHEAD),
                        Capability::GrantsEntryChoice,
                    )
            } else if let Modification::BorrowKeywords {
                keywords,
                from: LentFrom::RemovedFromDraft(_),
            } = modification
            {
                // The cards that lend them are in no deck, so no other card of the game says that
                // these keywords can be there.
                found | granted_keyword_capabilities(*keywords)
            } else if let Modification::HexproofFromChosenColor
            | Modification::HexproofFromOwnColors = modification
            {
                found | Capability::Hexproof.bit()
            } else if let Modification::CantHaveKeywords(_) = modification {
                found | Capability::ForbidKeywords.bit()
            } else if let Modification::AddProtection(from) = modification {
                found | protection_capabilities(*from)
            } else if let Modification::LoseProtectionFrom(_) = modification {
                found | Capability::LosesProtectionFromColors.bit()
            } else if let Modification::Lend(lent) = modification {
                found | loan_capabilities(lent)
            } else if let Modification::LoseThisAbility = modification {
                // The loss of a borrowed ability is a row of the table of grants.
                found | Capability::Grants.bit()
            } else if let Modification::GrantMayhem = modification {
                found | Capability::Mayhem.bit()
            } else if let Modification::GrantDredge(_) = modification {
                found | Capability::Dredge.bit()
            } else if let Modification::GrantMiracle(cost) = modification {
                // A draw asks as it does of a card that prints miracle, and counts the cards drawn.
                found
                    | Capability::Miracle.bit()
                    | Capability::CardsDrawn.bit()
                    | Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian)
                    | super::body::body_capabilities(vellum_card::GIVEN_MIRACLE_CAST.body())
                    | super::facts::facts_read_by(&vellum_card::GIVEN_MIRACLE_CAST)
            } else if let Modification::GrantFlashback {
                cost: vellum_card::FlashbackCost::Mana(cost),
            } = modification
            {
                found | flashback_for_mana(*cost)
            } else if let Modification::GrantMiracleReduced(_) = modification {
                found
                    | Capability::Miracle.bit()
                    | Capability::CardsDrawn.bit()
                    | super::body::body_capabilities(vellum_card::GIVEN_MIRACLE_CAST.body())
                    | super::facts::facts_read_by(&vellum_card::GIVEN_MIRACLE_CAST)
            } else if let Modification::GrantToCards(_) = modification {
                // The scan for activations in seldom used zones is where these are looked for,
                // in a hand too.
                found
                    | Capability::GivesCardAbilities.bit()
                    | Capability::ActivatesFromGraveyardOrExile.bit()
            } else if let Modification::GrantEncoreForManaValue = modification {
                found
                    | Capability::GivesCardAbilities.bit()
                    | Capability::ActivatesFromGraveyardOrExile.bit()
                    | super::body::body_capabilities(
                        vellum_card::GRANTED_ENCORE_FOR_MANA_VALUE.body(),
                    )
                    | super::facts::facts_read_by(&vellum_card::GRANTED_ENCORE_FOR_MANA_VALUE)
            } else {
                found
            }
        })
}

/// What `protection` reads apart from the colors a permanent has protection from: rows of the
/// table of grants, or its face, and whether a permanent was cast this turn, which is that it
/// was a spell its controller cast, and that it entered the battlefield this turn.
fn protection_capabilities(protection: Protection) -> Capabilities {
    match protection {
        Protection::ColorWords(_) | Protection::ChosenColor => Capabilities::NONE,
        // The color of a source that has left is its last known one (see CR 608.2h).
        Protection::SourceChosenColor => Capability::ReadsChosen.bit(),
        // A source that has left is what it last was, such as its counters (see CR 608.2h).
        Protection::From(filter) if filter.is_lost_by_leaving() => {
            Capability::ClassProtection.bit() | Capability::ReadsSourceStats.bit()
        }
        Protection::ManaValuesOf(_) => {
            Capability::ClassProtection.bit() | Capability::ReadsSourceStats.bit()
        }
        // Colorless has a bit beside those of the card types, read with them.
        Protection::From(_)
        | Protection::ColorsOf(_)
        | Protection::CardTypesOf(_)
        | Protection::OutsideCommanderIdentity
        | Protection::ColorlessOrChosenColor
        | Protection::ArtifactOrChosenColor => Capability::ClassProtection.bit(),
        Protection::ChosenName => {
            Capability::ClassProtection.bit() | Capability::ShieldsReadSource.bit()
        }
        Protection::PermanentsCastThisTurn => {
            Capability::ClassProtection.bit()
                | Capability::RemembersCast.bit()
                | Capability::EnteredThisTurn.bit()
        }
        Protection::Sparing(from, _) => {
            Capability::ClassProtection.bit() | protection_capabilities(*from)
        }
    }
}

/// The capabilities for an effect that lends the abilities of other cards ([`Modification::Lend`]).
fn loan_capabilities(lent: &Lent) -> Capabilities {
    Capability::Grants.bit()
        | Capability::GrantsMana.bit()
        | Capability::LendsAbilities.bit()
        | Capabilities::when(lent.which.triggered(), Capability::LendsTriggers)
        | Capabilities::when(lent.which.spending().is_some(), Capability::LentAnyColor)
        | Capabilities::when(
            matches!(lent.from, LentFrom::LibraryTop(_)),
            Capability::LendsLibraryTop,
        )
        // The spell may leave the stack before the ability that lends its card resolves.
        | Capabilities::when(
            matches!(lent.from, LentFrom::Carried),
            Capability::ReadsDepartedTriggeringSpell,
        )
        // A mana ability with such a limit is planned in sequence, as one that prints its limit
        // is ([`crate::table::is_planned`]).
        | Capabilities::when(lent.which.once_each_turn(), Capability::AbilityUsedThisTurn)
        | Capabilities::when(lent.which.once_each_turn(), Capability::PricedMana)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A keyword can be printed on a card or granted by an effect, and the rules of most apply
    /// either way. The exceptions: a granted devoid is too late to define a color (see CR 613.1e,
    /// CR 613.1f), and [`keyword_grants`] declares a granted read ahead's question itself.
    #[test]
    fn a_granted_keyword_has_the_capabilities_of_a_printed_one() {
        for &(keyword, name) in Keywords::NAMED {
            if keyword != Keywords::DEVOID && keyword != Keywords::READ_AHEAD {
                assert_eq!(
                    keyword_capabilities(keyword),
                    granted_keyword_capabilities(keyword),
                    "{name}"
                );
            }
        }
    }
}

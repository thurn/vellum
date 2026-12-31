//! What a rule change that gives spells a cost to pay rather than their mana cost needs, and what
//! an effect that gives the next spell storm does.
//!
//! Implements: none. Reads the rule changes of card definitions.

use vellum_card::cost::{CASUALTY_PARTS, CONSPIRE_PARTS, COPY_ON_CAST, STICKER_KICKER_PARTS};
use vellum_card::{
    Ability, CostPart, GIVEN_MADNESS_CAST, Governed, KeywordEffect, LinkedCast, NextSpellEffect,
    RuleChange, Zone,
};

use super::{Capabilities, Capability};

/// The facts of a rule change that gives spells emerge, or a cost of mana with a keyword or
/// without: the casts it offers, and what paying its cost and its keyword's condition read.
pub(super) fn facts(rule: &RuleChange) -> Capabilities {
    let mut found = mana_instead(rule);
    // Granted emerge is another cost, and sacrifices a permanent as part of it.
    if matches!(rule.what, Governed::GrantEmerge { .. }) {
        found |= Capability::KeyedCostRule.bit() | Capability::UsesPermanentToCast.bit();
    }
    if let Governed::KeyedCost { keyword, cost, .. } = rule.what {
        found |= Capability::KeyedCostRule.bit();
        found |= Capabilities::when(
            keyword.parts().iter().any(CostPart::requires_permanent),
            Capability::UsesPermanentToCast,
        );
        found |= Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian);
        // A filter asks which spells have freerunning ([`vellum_card::Filter::HasFreerunning`]), and
        // an ability a spell is given is a characteristic its face does not say (see CR 109.3).
        found |= Capabilities::when(
            keyword == vellum_card::CostKeyword::Freerunning,
            Capability::OtherZoneCharacteristics,
        );
        if let Some(condition) = keyword.condition() {
            found |= super::facts::facts_read_by_condition(condition);
        }
    }
    // Its casts are those of a card that prints the keyword, made from a graveyard.
    if let Governed::GraveyardKeyed { keyword, cost, .. } = rule.what {
        found |= Capability::SneakWindow.bit()
            | Capability::CastsFromGraveyard.bit()
            | beside(keyword.parts());
        found |= Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian);
    }
    if let Governed::GrantWarp { cost, .. } = rule.what {
        // A spell cast for the cost creates the delayed ability of a printed warp.
        const WARP: Ability = Ability::warp();
        found |= Capability::KeyedCostRule.bit()
            | Capability::CastResolutionTriggers.bit()
            | super::body::body_capabilities(WARP.body())
            | super::facts::facts_read_by(&WARP);
        found |= Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian);
    }
    // A spell cast for the cost is given the ability of a printed evoke as it becomes cast.
    if let Governed::GrantEvoke { cost, .. } = rule.what {
        const EVOKE: Ability = Ability::evoke();
        found |= Capability::KeyedCostRule.bit()
            | Capability::CastResolutionTriggers.bit()
            | super::body::body_capabilities(EVOKE.body())
            | super::facts::facts_read_by(&EVOKE);
        found |= Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian);
    }
    // A spell cast for granted offspring is given its own enters trigger as it becomes cast
    // (see CR 702.175a–b).
    if let Governed::GrantOffspring { cost, .. } = rule.what {
        const OFFSPRING: Ability = Ability::offspring();
        found |= Capability::CastResolutionTriggers.bit()
            | super::body::body_capabilities(OFFSPRING.body())
            | super::facts::facts_read_by(&OFFSPRING);
        found |= Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian);
    }
    // A discard reads the grant where it reads a printed madness, and the card's trigger is the same.
    // The payment that discards a card with a madness of its own too asks which applies.
    if let Governed::GrantMadness(_) = rule.what {
        found |= Capability::CastResolutionTriggers.bit()
            | Capability::ManaReplacementOrder.bit()
            | super::body::body_capabilities(GIVEN_MADNESS_CAST.body())
            | super::facts::facts_read_by(&GIVEN_MADNESS_CAST);
    }
    // Whether the spell was cast from a hand is asked as it resolves (see CR 702.88a), and its own
    // face does not say that it will be. Its delayed ability is that of a printed rebound.
    if let Governed::GrantRebound(_) = rule.what {
        const REBOUND: Ability = Ability::rebound();
        found |= Capability::RemembersCast.bit()
            | Capability::RemembersCastZone.bit()
            | super::body::body_capabilities(REBOUND.body())
            | super::facts::facts_read_by(&REBOUND);
    }
    // Priority reads the split second of the spells on the stack (see CR 702.61a).
    if let Governed::GrantSplitSecond(_) = rule.what {
        found |= Capability::StackStatics.bit();
    }
    found |= blitz(rule) | sticker_kicker(rule);
    found |= copied_on_cast(rule);
    // Where the spell was cast from is asked again as it becomes cast (see CR 601.2i).
    found |= Capabilities::when(
        matches!(rule.what, Governed::GrantConspireFrom { .. }),
        Capability::RemembersCastZone,
    );
    // Its replicate cost is its mana cost or one of mana, and its copy triggers on the cast (see
    // CR 702.56a).
    if let Governed::GrantReplicate(_) | Governed::GrantReplicateCost { .. } = rule.what {
        const REPLICATE: Ability = Ability::replicate();
        found |= Capability::Replicate.bit()
            | Capability::CastResolutionTriggers.bit()
            | super::body::body_capabilities(REPLICATE.body())
            | super::facts::facts_read_by(&REPLICATE);
    }
    if let Governed::PayMoreForCounters { .. } = rule.what {
        found |= Capability::Replicate.bit();
    }
    // Each permanent that offers it remembers that it was used this turn.
    found |= if let Governed::CastFreeOnceEachTurn { .. } = rule.what {
        Capability::KeyedCostRule.bit() | Capability::AbilityUsedThisTurn.bit()
    } else if let Governed::LifeForManaValueOnce { .. } = rule.what {
        Capability::KeyedCostRule.bit()
            | Capability::AbilityUsedThisTurn.bit()
            | Capability::LifeForManaValue.bit()
    } else {
        Capabilities::NONE
    };
    // Another alternative cost that a rule gives, offered where the keyword costs are.
    found |= Capabilities::when(
        matches!(rule.what, Governed::CollectEvidenceInstead { .. }),
        Capability::KeyedCostRule,
    );
    if let Governed::CastFromLibraryTopWithParts { parts, .. } = rule.what {
        found |= beside(parts);
    }
    if let Governed::LinkedCast(linked) = rule.what {
        found |= linked_cast(linked);
    }
    found
}

/// What a rule change that gives spells sticker kicker needs: a spell that is kicked gives its caster
/// a ticket counter (see CR 702.33h).
fn sticker_kicker(rule: &RuleChange) -> Capabilities {
    let Governed::GrantStickerKicker { cost, .. } = rule.what else {
        return Capabilities::NONE;
    };
    beside(&STICKER_KICKER_PARTS) | Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian)
}

/// What a rule change that gives creature spells blitz needs. A spell cast for the cost gains haste and
/// the dies trigger as it becomes cast, and creates its delayed ability as it resolves (see CR
/// 702.152a).
fn blitz(rule: &RuleChange) -> Capabilities {
    const DRAW: Ability = Ability::GIVEN_BLITZ_DRAW;
    const SACRIFICE: Ability = Ability::BLITZ_SACRIFICE;
    if !matches!(rule.what, Governed::GrantBlitzAtManaCost(_)) {
        return Capabilities::NONE;
    }
    Capability::KeyedCostRule.bit()
        | Capability::CastResolutionTriggers.bit()
        | super::body::body_capabilities(DRAW.body())
        | super::facts::facts_read_by(&DRAW)
        | super::body::body_capabilities(SACRIFICE.body())
        | super::facts::facts_read_by(&SACRIFICE)
}

/// What a rule change that gives spells conspire or casualty needs. Conspire taps two creatures and
/// casualty sacrifices one with enough power, and the copy of either triggers on the cast, as that
/// of the printed keyword does (see CR 702.78a, see CR 702.153a).
fn copied_on_cast(rule: &RuleChange) -> Capabilities {
    let parts = if let Governed::GrantConspire(_) | Governed::GrantConspireFrom { .. } = rule.what {
        Some(&CONSPIRE_PARTS[..])
    } else if let Some((_, minimum)) = rule.what.given_casualty() {
        usize::from(minimum)
            .checked_sub(1)
            .and_then(|index| CASUALTY_PARTS.get(index))
            .map(|parts| &parts[..])
    } else {
        return Capabilities::NONE;
    };
    Capability::CastResolutionTriggers.bit()
        | super::body::body_capabilities(COPY_ON_CAST.body())
        | super::facts::facts_read_by(&COPY_ON_CAST)
        | parts.map_or(Capabilities::NONE, beside)
}

/// What a permission to cast some of the cards a permanent exiled needs: the casts it offers, for
/// nothing or for another cost, the use it remembers, and the turn each card was exiled.
fn linked_cast(linked: &LinkedCast) -> Capabilities {
    Capability::CastsExiled.bit()
        | Capabilities::when(linked.once, Capability::AbilityUsedThisTurn)
        | Capabilities::when(linked.this_turn, Capability::ReadsExiledThisTurn)
        | Capabilities::when(linked.free, Capability::AlternativeCostRule)
        | beside(linked.extra)
}

/// What an ability that lets a spell be cast from a graveyard for a cost beside its others needs: a
/// permanent's permission each turn, or one the card itself was granted.
pub(super) fn graveyard_casts(ability: &vellum_card::Ability) -> Capabilities {
    let each_turn = ability.graveyard_cast_paying().map(|terms| terms.parts);
    (each_turn.or_else(|| ability.cast_this_from_graveyard())).map_or(Capabilities::NONE, |parts| {
        Capability::CastsFromGraveyard.bit() | beside(parts)
    })
}

/// What paying `parts` beside a spell's other costs needs, as a permission to cast the spell asks
/// ([`vellum_card::AddedGrant`]).
pub(super) fn beside(parts: &[CostPart]) -> Capabilities {
    Capabilities::when(
        parts.iter().any(CostPart::requires_permanent),
        Capability::UsesPermanentToCast,
    ) | Capabilities::when(
        parts.iter().any(super::facts::is_counter_payment),
        Capability::PlayerCounters,
    ) | takes_half(parts)
        | parts.iter().fold(Capabilities::NONE, |found, part| {
            found | super::facts::facts_read_by_cost_filters(part)
        })
}

/// What a cost with `parts` needs if one of them is half of its caster's permanents of a kind.
pub(super) fn takes_half<'a>(parts: impl IntoIterator<Item = &'a CostPart>) -> Capabilities {
    Capabilities::when(
        parts.into_iter().any(|part| part.halved().is_some()),
        Capability::CostsHalf,
    )
}

/// What a rule change that lets spells be cast for some mana rather than their mana cost needs: the
/// casts it offers, and the abilities used where it does so once each turn.
fn mana_instead(rule: &RuleChange) -> Capabilities {
    let Governed::AlternativeCost {
        cost: Some(cost),
        parts,
        once_each_turn,
        ..
    } = rule.what
    else {
        return Capabilities::NONE;
    };
    Capability::KeyedCostRule.bit()
        | Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian)
        | Capabilities::when(once_each_turn, Capability::AbilityUsedThisTurn)
        | beside(parts)
}

/// The capabilities of a cost that a chosen object reduces: emerge and offering sacrifice a
/// permanent as part of the spell's cost, and harmonize taps one. Harmonize casts its card from a
/// graveyard, and whether offering's cost can be paid says whether the spell may be cast now.
pub(super) fn reduced(keyword: vellum_card::ReducingKeyword) -> Capabilities {
    let mut found = Capability::UsesPermanentToCast.bit();
    if keyword.zone() == Zone::Graveyard {
        found |= Capability::GraveyardCasts.bit();
    }
    if keyword.as_instant() {
        found |= Capability::FlashConditions.bit();
    }
    found
}

/// What a game needs for an instruction that gives a player's next spell storm
/// ([`NextSpellEffect::NextSpellHasStorm`]): the mark is taken off the player as that spell becomes
/// cast, and the spell's ability is that of a printed storm (see CR 702.40a).
pub(super) fn next_spell_storm(keyword: &KeywordEffect) -> Capabilities {
    const STORM: Ability = Ability::storm();
    if !matches!(
        keyword,
        KeywordEffect::NextSpell(NextSpellEffect::NextSpellHasStorm(..))
    ) {
        return Capabilities::NONE;
    }
    Capability::ProtectsNextSpell.bit()
        | super::body::body_capabilities(STORM.body())
        | super::facts::facts_read_by(&STORM)
}

/// What a game needs for an instruction that gives a player's next matching spell cascade
/// ([`NextSpellEffect::NextSpellCascade`]): the mark is taken off the player as that spell becomes
/// cast, and the spell's ability is that of a printed cascade (see CR 702.85a).
pub(super) fn next_spell_cascade(keyword: &KeywordEffect) -> Capabilities {
    const CASCADE: Ability = Ability::cascade();
    if !matches!(
        keyword,
        KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellCascade(_) | NextSpellEffect::NextCascadeFor(_)
        )
    ) {
        return Capabilities::NONE;
    }
    Capability::ProtectsNextSpell.bit()
        | super::body::body_capabilities(CASCADE.body())
        | super::facts::facts_read_by(&CASCADE)
}

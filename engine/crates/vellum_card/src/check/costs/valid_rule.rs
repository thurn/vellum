//! Whether a rule change is one a definition may hold.

/// Zone prohibitions need a source zone and a prohibition timing.
pub(in crate::check) const fn valid_rule(rule: Option<&crate::RuleChange>) -> bool {
    if let Some(rule) = rule
        && let crate::Governed::Enter(_) = rule.what
    {
        matches!(rule.when, crate::When::Never)
    } else if let Some(rule) = rule
        && let crate::Governed::CastFromZone { zones, .. }
        | crate::Governed::PlayFromZone { zones }
        | crate::Governed::EnterFromZone { from: zones, .. } = rule.what
    {
        matches!(rule.when, crate::When::Never)
            && !zones.is_empty()
            && crate::ZoneSet::ALL.includes(zones)
    } else if let Some(rule) = rule
        && let crate::Governed::KeyedCost { keyword, cost, .. }
        | crate::Governed::GraveyardKeyed { keyword, cost, .. } = rule.what
    {
        // "Your graveyard" is the controller's own.
        let in_graveyard = matches!(rule.what, crate::Governed::GraveyardKeyed { .. });
        matches!(rule.when, crate::When::AsUsual)
            && (!in_graveyard || matches!(rule.players, crate::Players::You))
            && keyword.may_be_given(cost, in_graveyard)
    } else if let Some(rule) = rule
        && let crate::Governed::GrantWarp { cost, .. } = rule.what
    {
        // "Cards in your hand": the hand is the controller's own.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && cost.x == 0
    } else if let Some(rule) = rule
        && let crate::Governed::GrantMadness(_)
        | crate::Governed::GrantRebound(_)
        | crate::Governed::GrantSplitSecond(_)
        | crate::Governed::GrantConspire(_)
        | crate::Governed::PayMoreForCounters { .. }
        | crate::Governed::GrantReplicate(_) = rule.what
    {
        // "Each card you own": its owner discards it, and is the one who may cast it. "Spells you
        // control": the player who cast the spell is the one who casts it again. "Spell you cast":
        // its caster pays for conspire or replicate, or extra mana for counters.
        matches!(rule.when, crate::When::AsUsual) && matches!(rule.players, crate::Players::You)
    } else if let Some(rule) = rule
        && let crate::Governed::GrantConspireFrom { from, .. } = rule.what
    {
        // As conspire from anywhere, but of spells cast from some zone.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && !from.is_empty()
    } else if let Some(rule) = rule
        && let Some((_, minimum)) = rule.what.given_casualty()
    {
        // Its caster sacrifices the creature. The parts say which numbers a cost is written for.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && minimum > 0
            && minimum as usize <= crate::cost::CASUALTY_PARTS.len()
    } else if let Some(rule) = rule
        && let crate::Governed::GrantStickerKicker { cost, .. } = rule.what
    {
        // Its caster pays for each instance once, for a cost of mana that is written out.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && cost.x == 0
    } else if let Some(rule) = rule
        && let crate::Governed::GrantReplicateCost { .. }
        | crate::Governed::StationsWithPowerTimes { .. } = rule.what
    {
        says_its_number(rule)
    } else if let Some(rule) = rule
        && let crate::Governed::CastFreeOnceEachTurn { from, .. } = rule.what
    {
        // The zones a card is offered in for its own cost: a cast from a graveyard is offered apart.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && !from.is_empty()
            && crate::ZoneSet::HAND
                .union(crate::ZoneSet::LIBRARY)
                .union(crate::ZoneSet::EXILE)
                .includes(from)
    } else if let Some(rule) = rule
        && let crate::Governed::LifeForManaValueOnce { from, .. } = rule.what
    {
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && !from.is_empty()
    } else if let Some(rule) = rule
        && let crate::Governed::CollectEvidenceInstead { evidence, .. } = rule.what
    {
        // Evidence 0 would be a free cast in other words.
        matches!(rule.when, crate::When::AsUsual) && evidence > 0
    } else if let Some(rule) = rule
        && rule.what.given_assist().is_some()
    {
        // "The first spell you cast": its filter and its count are of one player's spells.
        matches!(rule.when, crate::When::AsUsual) && matches!(rule.players, crate::Players::You)
    } else if let Some(rule) = rule
        && let Some((_, keyword)) = rule.what.given_payment()
    {
        use crate::Keywords;
        // One keyword that pays with objects as a spell is cast.
        // "The first spell you cast": its filter and its count are of one player's spells.
        matches!(rule.when, crate::When::AsUsual)
            && (rule.what.first_cast_of().is_none() || matches!(rule.players, crate::Players::You))
            && matches!(
                keyword,
                Keywords::DELVE | Keywords::CONVOKE | Keywords::IMPROVISE
            )
    } else if let Some(rule) = rule
        && let crate::Governed::GrantCastAbility { .. }
        | crate::Governed::GrantFirstCastAbility { .. } = rule.what
    {
        matches!(rule.when, crate::When::AsUsual)
    } else if let Some(rule) = rule
        && let crate::Governed::LifeForMana(color) | crate::Governed::LifeForLess { color, .. } =
            rule.what
    {
        // {C} is no colored symbol, so no rule makes life pay for one (see CR 107.4f).
        matches!(rule.when, crate::When::AsUsual) && !matches!(color, crate::ManaColor::Colorless)
    } else if let Some(rule) = rule
        && let Some(life) = rule.what.life_for_mana()
    {
        matches!(rule.when, crate::When::AsUsual) && life > 0
    } else if let Some(rule) = rule
        && let crate::Governed::LoyaltyCosts(added) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && added != 0
    } else if let Some(rule) = rule
        && let crate::Governed::ExtraLoyaltyActivations(added)
        | crate::Governed::ExtraPowerUpActivations(added) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && added > 0
    } else if let Some(rule) = rule
        && let crate::Governed::ExtraDevotion(added) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && added > 0
    } else if let Some(rule) = rule
        && let crate::Governed::Equip(equip) = rule.what
    {
        // Both are said of "you", the player who activates.
        matches!(rule.players, crate::Players::You)
            && matches!(
                (equip, rule.when),
                (crate::EquipRule::Timing, crate::When::AsInstant)
                    | (
                        crate::EquipRule::FirstIsFree | crate::EquipRule::FirstEachTurnIsFree,
                        crate::When::AsUsual
                    )
            )
    } else if let Some(rule) = rule
        && let crate::Governed::SpendAnyTypeToActivate(objects)
        | crate::Governed::SpendColorAsAnyColor(_, objects) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && matches!(objects, crate::Objects::This)
    } else {
        true
    }
}

/// Whether a rule change with a written replicate cost, or one that has a creature station with its
/// power some number of times, is for "you" and writes a cost or a number that means something.
const fn says_its_number(rule: &crate::RuleChange) -> bool {
    if !matches!(rule.when, crate::When::AsUsual) || !matches!(rule.players, crate::Players::You) {
        return false;
    }
    if let crate::Governed::GrantReplicateCost { cost, .. } = rule.what {
        // Its caster pays it any number of times, so it is some mana, of symbols that ask for no
        // choice of their own.
        !cost.is_empty() && cost.x == 0 && cost.hybrid.phyrexian() == 0
    } else if let crate::Governed::StationsWithPowerTimes { creatures, factor } = rule.what {
        matches!(creatures, crate::Objects::This) && factor > 1
    } else {
        false
    }
}

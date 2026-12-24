//! What a card's rule changes need a game to keep, as [`super::facts`] says it of the abilities.
//!
//! Implements: none. Reads the facts that rule changes name.

use vellum_card::{Ability, CostPart, Filter, Governed, PlayerRules, RuleChange};

use super::body::exile_facts;
use super::facts::{facts_read_by, facts_read_by_condition};
use super::{Capabilities, Capability};

/// The facts a rule change reads: a limit of one card drawn each turn reads how many cards each
/// player it applies to drew this turn.
pub(super) fn facts_read_by_rule(rule: &RuleChange) -> Capabilities {
    let mut found = Capabilities::when(rule.limits_cast_mana_value(), Capability::DynamicCastLimit);
    if let Governed::SpellCap { spells, .. } = rule.what {
        found |= if spells == Filter::Any {
            Capability::SpellsCast.bit()
        } else {
            Capability::NoncreatureSpellsCast.bit()
        };
    }
    // "Spells you cast from your graveyard cost {2} less": the spell remembers its zone, as it
    // is on the stack when its cost is determined.
    found |= Capabilities::when(
        matches!(rule.what, Governed::SpellCosts { spells, .. } if spells.cast_zone().is_some()),
        Capability::RemembersCastZone,
    );
    found |= Capabilities::when(
        rule.what.ability_cost().is_some(),
        Capability::AbilityCostReduction,
    );
    // A mana ability whose cost is raised has a price, whatever its card says.
    if matches!(rule.what, Governed::AbilityCosts(cost) if cost.more > 0) {
        found |= Capability::ActivationTax.bit() | Capability::PricedMana.bit();
    }
    found |= Capabilities::when(
        matches!(
            rule.what,
            Governed::AlternativeCost { .. }
                | Governed::CastFromLibraryTop { pay_life: true, .. }
                | Governed::CastExiledWithThis { pay_life: true, .. }
        ),
        Capability::AlternativeCostRule,
    ) | Capabilities::when(
        crate::rule_changes::RuleKind::of(rule)
            == Ok(crate::rule_changes::RuleKind::CantActivateMana),
        Capability::ManaLocks,
    );
    found |= Capabilities::when(
        matches!(
            rule.what,
            Governed::PlayLandsFrom(vellum_card::Zone::Library)
                | Governed::CastFromLibraryTop { .. }
        ) || matches!(rule.what, Governed::Player(changes)
        if changes.intersects(
            PlayerRules::LOOK_AT_TOP_OF_LIBRARY.union(PlayerRules::TOP_CARD_REVEALED)
        )),
        Capability::LibraryTop,
    );
    found |= Capabilities::when(
        matches!(rule.what, Governed::CastFromGraveyard { .. }),
        Capability::CastsFromGraveyard,
    );
    found |= exile_facts(rule)
        | Capabilities::when(
            matches!(
                rule.what,
                Governed::SpellCosts { nth: Some(_), .. }
                    | Governed::AlternativeCost { nth: Some(_), .. }
            ),
            Capability::TracksSpellCasts,
        );
    // A rule may give any spell a keyword that pays with objects.
    found |= Capabilities::when(
        matches!(rule.what, Governed::GrantPayment { .. }),
        Capability::PaysWithObjects,
    );
    if let Governed::KeyedCost { keyword, cost, .. } = rule.what {
        found |= Capability::KeyedCostRule.bit();
        found |= Capabilities::when(
            keyword.parts().iter().any(CostPart::requires_permanent),
            Capability::UsesPermanentToCast,
        );
        found |= Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian);
        if let Some(condition) = keyword.condition() {
            found |= facts_read_by_condition(condition);
        }
    }
    if let Governed::GrantWarp { cost, .. } = rule.what {
        // A spell cast for the cost creates the delayed ability of a printed warp.
        const WARP: Ability = Ability::warp();
        found |= Capability::KeyedCostRule.bit()
            | Capability::CastResolutionTriggers.bit()
            | super::body::body_capabilities(WARP.body())
            | facts_read_by(&WARP);
        found |= Capabilities::when(cost.phyrexian() > 0, Capability::Phyrexian);
    }
    if let Governed::Player(changes) = rule.what {
        found |=
            Capabilities::when(
                changes.contains(PlayerRules::ONE_DRAW_EACH_TURN),
                Capability::CardsDrawn,
            ) | Capabilities::when(!changes.hexproof_colors().is_empty(), Capability::Hexproof)
                | Capabilities::when(
                    !changes.unspent_mana().is_empty(),
                    Capability::KeepsUnspentMana,
                );
    }
    found
}

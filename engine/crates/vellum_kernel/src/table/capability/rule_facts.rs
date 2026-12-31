//! What a card's rule changes need a game to keep, as [`super::facts`] says it of the abilities.
//!
//! Implements: none. Reads the facts that rule changes name.

use std::cell::RefCell;

use vellum_card::{
    Ability, Behavior, CostedAbilities, Effect, EquipRule, Face, Filter, Governed, PlayerRules,
    RuleChange, Types,
};

use super::body::exile_facts;
use super::{Capabilities, Capability};

/// Whether a [`Governed::SpellCap`] is counted by `TurnFlag::NoncreatureSpellCast`.
fn is_one_noncreature_cap(spells: Filter, limit: u8) -> bool {
    matches!(spells, Filter::Not(&Filter::Types(types)) if types == Types::CREATURE) && limit <= 1
}

/// Adds the filter of each [`Governed::SpellCap`] on `face` (in a static ability or a resolved
/// effect) that is counted via `Tallies::counted_casts` (neither `Filter::Any` nor one
/// noncreature spell) to `filters`.
pub(super) fn push_spell_cap_filters(face: &Face, filters: &mut Vec<Filter>) {
    let push = |rule: &RuleChange, out: &mut Vec<Filter>| {
        if let Governed::SpellCap { spells, limit } = rule.what
            && spells != Filter::Any
            && !is_one_noncreature_cap(spells, limit)
            && !out.contains(&spells)
        {
            out.push(spells);
        }
    };
    let out = RefCell::new(filters);
    for ability in face.abilities.iter().chain(face.grants) {
        if let Some(rule) = ability.rule() {
            push(rule, &mut out.borrow_mut());
        }
        if let Behavior::Data(effect) = ability.body() {
            effect.any(&|instruction| {
                if let Effect::ChangeRule { rule, .. } = instruction {
                    push(rule, &mut out.borrow_mut());
                }
                false
            });
        }
    }
}

/// Whether `ability` limits how often players venture into the dungeon each turn
/// ([`Governed::VentureCap`]), as a static ability or as it resolves.
pub(super) fn caps_ventures(ability: &Ability) -> bool {
    let caps = |rule: &RuleChange| matches!(rule.what, Governed::VentureCap(_));
    ability.rule().is_some_and(caps)
        || matches!(ability.body(), Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(instruction, Effect::ChangeRule { rule, .. } if caps(rule))
        }))
}

/// Whether `rule` asks which activated ability of a turn is the first to target a creature its
/// player controls ([`CostedAbilities::FirstTargetingOwnCreature`]).
pub(super) fn counts_own_creatures_aimed(rule: &RuleChange) -> bool {
    (rule.what.ability_cost())
        .is_some_and(|(cost, _)| cost.only == CostedAbilities::FirstTargetingOwnCreature)
}

/// Whether `rule` asks which power-up ability of a turn is the player's first
/// ([`CostedAbilities::FirstPowerUpFree`]).
pub(super) fn counts_power_ups(rule: &RuleChange) -> bool {
    (rule.what.ability_cost())
        .is_some_and(|(cost, _)| cost.only == CostedAbilities::FirstPowerUpFree)
}

/// Whether `rule` asks which card a player foretells in a turn is their first
/// ([`CostedAbilities::FirstForetellEachTurn`]).
pub(super) fn counts_foretelling(rule: &RuleChange) -> bool {
    (rule.what.ability_cost())
        .is_some_and(|(cost, _)| cost.only == CostedAbilities::FirstForetellEachTurn)
}

/// Whether `rule` changes what kicked spells cost, or what spells of some power do, or what those
/// that share a card type with a linked card do, or what spells owned or not owned by their caster
/// cost or may be paid for with.
fn spell_price_facts(rule: &RuleChange) -> Capabilities {
    // What pays for a spell its caster doesn't own is read of the spell as its cost is.
    if let Governed::SpendAsAnyColorToCast(spells) = rule.what {
        return Capabilities::when(spells.asks_if_owned(), Capability::PricesOwner);
    }
    let Governed::SpellCosts { spells, .. } = rule.what else {
        return Capabilities::NONE;
    };
    Capabilities::when(spells.asks_if_kicked(), Capability::PricesKicked)
        | Capabilities::when(spells.asks_power(), Capability::PricesPower)
        | Capabilities::when(spells.asks_if_owned(), Capability::PricesOwner)
        | Capabilities::when(
            spells.shares_card_type_with().is_some(),
            Capability::PricesByLinkedExile,
        )
}

/// The facts a rule change reads: a limit of one card drawn each turn reads how many cards each
/// player it applies to drew this turn.
#[allow(clippy::too_many_lines, reason = "one check per rule capability")]
pub(super) fn facts_read_by_rule(rule: &RuleChange) -> Capabilities {
    let mut found = Capabilities::when(rule.limits_cast_mana_value(), Capability::DynamicCastLimit);
    if let Governed::SpellCap { spells, limit } = rule.what {
        found |= if spells == Filter::Any {
            Capability::SpellsCast.bit()
        } else if is_one_noncreature_cap(spells, limit) {
            Capability::NoncreatureSpellsCast.bit()
        } else {
            Capability::TracksSpellCasts.bit()
        };
    }
    found |= Capabilities::when(
        matches!(rule.what, Governed::MoreSpellsThisTurn(_))
            || matches!(
                rule.players,
                vellum_card::Players::OpponentsWho(vellum_card::TurnDeed::CastASpell)
            ),
        Capability::SpellsCast,
    );
    // "Spells you cast from your graveyard cost {2} less": the spell remembers its zone, as it
    // is on the stack when its cost is determined. "Noncreature spells you cast from exile have
    // convoke" and "Instant and sorcery spells you cast from your hand have cascade" ask the same.
    found |= Capabilities::when(
        matches!(
            rule.what,
            Governed::SpellCosts { spells, .. }
                | Governed::GrantPayment { spells, .. }
                | Governed::GrantCastAbility { spells, .. }
                if spells.asks_cast_zone()
        ) || (rule.what.first_cast_of()).is_some_and(|spells| spells.asks_cast_zone()),
        Capability::RemembersCastZone,
    );
    found |= ability_cost_facts(rule) | spell_price_facts(rule);
    found |= Capabilities::when(
        matches!(
            rule.what,
            Governed::AlternativeCost { cost: None, .. }
                | Governed::CastFromLibraryTop { pay_life: true, .. }
                | Governed::CastExiledWithThis { pay_life: true, .. }
                | Governed::CastFromGraveyardForLife(_)
        ),
        Capability::AlternativeCostRule,
    ) | lock_and_hand_facts(rule);
    found |= Capabilities::when(
        matches!(
            rule.what,
            Governed::PlayLandsFrom(vellum_card::Zone::Library)
                | Governed::PlayMatchingLandsFrom {
                    zone: vellum_card::Zone::Library,
                    ..
                }
                | Governed::CastFromLibraryTop { .. }
                | Governed::PlotFromLibraryTop
                | Governed::PlayOpponentLibraryTop { .. }
                | Governed::CastFromLibraryTopOnceEachTurn { .. }
                | Governed::PlayFromLibraryTopOnceEachTurn { .. }
                | Governed::CastFromLibraryTopWithParts { .. }
                | Governed::CastFromLibraryTopWithHaste(_)
                | Governed::CastTopWithCounter { .. }
        ) || matches!(rule.what, Governed::Player(changes)
        if changes.intersects(
            PlayerRules::LOOK_AT_TOP_OF_LIBRARY.union(PlayerRules::TOP_CARD_REVEALED)
        )),
        Capability::LibraryTop,
    );
    // "If you cast a spell this way, you may cast it as though it had flash."
    // The choices made once the spell is on the stack ask whether it was cast so.
    if matches!(rule.what, Governed::CastFromLibraryTop { .. })
        && matches!(rule.when, vellum_card::When::AsInstant)
    {
        found |= Capability::FlashConditions.bit() | Capability::RemembersCastZone.bit();
    }
    found |= Capabilities::when(
        rule.what.graveyard_casts().is_some(),
        Capability::CastsFromGraveyard,
    );
    // "And is a Vampire in addition to its other types", of the spell while it is on the stack.
    found |= Capabilities::when(
        (rule.what.graveyard_casts()).is_some_and(|casts| !casts.changed.is_empty()),
        Capability::OtherZoneCharacteristics,
    );
    // The effect of a spell asks each card in a graveyard for the name, beside its real one.
    if matches!(rule.what, Governed::CountedAsNamedBySpell { .. }) {
        found |= Capability::CountsAsNamed.bit() | Capability::SameName.bit();
    }
    found |= exile_facts(rule)
        | Capabilities::when(
            matches!(
                rule.what,
                Governed::SpellCosts { nth: Some(_), .. }
                    | Governed::AlternativeCost { nth: Some(_), .. }
            ) || rule.what.first_cast_of().is_some(),
            Capability::TracksSpellCasts,
        );
    // Paying for the spell asks whether another player helps, as for a printed assist (see CR 702.132a).
    found |= Capabilities::when(rule.what.given_assist().is_some(), Capability::Assist);
    // A rule may give any spell a keyword that pays with objects.
    found |= Capabilities::when(
        rule.what.given_payment().is_some(),
        Capability::PaysWithObjects,
    ) | Capabilities::when(
        matches!(
            rule.what,
            Governed::LifeForMana(_) | Governed::LifeForLess { .. }
        ),
        Capability::Phyrexian,
    ) | Capabilities::when(
        matches!(rule.what, Governed::UmbraArmor(_)),
        Capability::ReplacesDestruction,
    ) | Capabilities::when(
        matches!(
            rule.what,
            Governed::CantTargetWhenCasting(_) | Governed::BecomeEnchanted(_)
        ),
        Capability::LimitsCastTargets,
    ) | Capabilities::when(
        // The colors and card types of an ability's source that leaves before the ability resolves are kept, as
        // they are for hexproof from a color (see CR 608.2b).
        matches!(
            rule.what,
            Governed::TargetedBySource(..)
                | Governed::CantBeTargetedByOpponentsAbilities { .. }
                | Governed::CantBeTargetedByAbilities { .. }
        ),
        Capability::Hexproof,
    );
    // Each creature remembers the players it was declared attacking this turn.
    found |= Capabilities::when(
        matches!(rule.what, Governed::CannotRepeatDefender),
        Capability::RemembersAttacks,
    );
    found | super::given_costs::facts(rule) | player_rule_facts(rule)
}

/// What a ban on some sources' mana abilities, a permission to play the cards of an opponent's
/// hand and one to play exiled cards for less mana need. A spell cast under the last remembers what
/// it costs less, which is read with the reductions that a spell says of itself.
fn lock_and_hand_facts(rule: &RuleChange) -> Capabilities {
    use crate::rule_changes::RuleKind;
    let spares_mana = matches!(
        rule.what,
        Governed::ActivateAbilities {
            mana_abilities: false,
            ..
        }
    );
    Capabilities::when(
        matches!(
            RuleKind::of(rule),
            Ok(RuleKind::CantActivateMana
                | RuleKind::CantActivateNamedMana
                | RuleKind::CantActivateAny
                | RuleKind::CantActivateOn)
        ) && !spares_mana,
        Capability::ManaLocks,
    ) | Capabilities::when(
        // All of the mana made has to be spent, so the funds that a payment counts don't say
        // whether it can be paid.
        std::ptr::eq(rule, &raw const vellum_card::MANA_ONLY_FROM_LANDS),
        Capability::MarksMana,
    ) | Capabilities::when(
        matches!(rule.what, Governed::PlayFromHandOf { .. }),
        Capability::PlaysFromTheirHand,
    ) | Capabilities::when(
        matches!(rule.what, Governed::PlayExiledWithThisForLess(_)),
        Capability::SelfCostReduction,
    ) | Capabilities::when(
        matches!(rule.what, Governed::PlayExiledWithThisForLess(_)),
        Capability::CastsExiled,
    ) | Capabilities::when(
        // The colors of a source that has left are those it had (see CR 608.2h).
        matches!(rule.what, Governed::DamageSourceIsColorless(_)),
        Capability::ShieldsReadSource,
    )
}

/// The facts a rule that changes a player or gives them protection reads.
fn player_rule_facts(rule: &RuleChange) -> Capabilities {
    // A source can leave before its ability resolves. Keep the name it had then, including
    // the name it copied (see CR 608.2h).
    if let Governed::PlayerProtection(vellum_card::Protection::ChosenName) = rule.what {
        return Capability::ShieldsReadSource.bit();
    }
    let Governed::Player(changes) = rule.what else {
        return Capabilities::NONE;
    };
    Capabilities::when(
        changes.contains(PlayerRules::ONE_DRAW_EACH_TURN),
        Capability::CardsDrawn,
    ) | Capabilities::when(
        changes.contains(PlayerRules::DRAWS_REVEALED),
        Capability::WatchesDraws,
    ) | Capabilities::when(!changes.hexproof_colors().is_empty(), Capability::Hexproof)
        | Capabilities::when(
            !changes.unspent_mana().is_empty()
                || changes.contains(PlayerRules::UNSPENT_MANA_LOSES_LIFE),
            Capability::KeepsUnspentMana,
        )
}

/// What a rule that changes what activating abilities costs has the game read.
fn ability_cost_facts(rule: &RuleChange) -> Capabilities {
    let mut found = Capabilities::when(
        rule.what.ability_cost().is_some()
            || matches!(
                rule.what,
                Governed::Equip(EquipRule::FirstIsFree | EquipRule::FirstEachTurnIsFree)
            ),
        Capability::AbilityCostReduction,
    );
    // A mana ability whose cost is raised has a price, whatever its card says. It has no
    // target, so a raise read from the targets never reaches one.
    if matches!(rule.what, Governed::AbilityCosts(cost) if cost.more > 0 && cost.targeting.is_none())
    {
        found |= Capability::ActivationTax.bit() | Capability::PricedMana.bit();
    }
    // So does one that a permanent is sacrificed for, which waits for its price of {0}. The ability
    // of another permanent may make the mana that is paid first, and which permanents
    // are sacrificed is asked as the action runs.
    if matches!(rule.what, Governed::AbilityCostPart { .. }) {
        found |= Capability::ActivationTax.bit()
            | Capability::PricedMana.bit()
            | Capability::ActivationSacrifice.bit()
            | Capability::ManaReplacementOrder.bit();
    }
    // A spell may owe permanents too, and the mana abilities that pay for it must leave them.
    if let Governed::SpellCosts {
        change: vellum_card::SpellCost::PartPerSymbol(..),
        ..
    } = rule.what
    {
        found |= Capability::UsesPermanentToCast.bit() | Capability::ManaReplacementOrder.bit();
    }
    // So does one that takes more life.
    if matches!(rule.what, Governed::ManaAbilitiesCostLife { .. }) {
        found |= Capability::ActivationTax.bit()
            | Capability::PricedMana.bit()
            | Capability::LifeOrUnlimitedMana.bit();
    }
    // The mana that lands of other players make remembers that it only casts spells. Their
    // controllers choose the type of what an Aura adds as the activation runs.
    found |= Capabilities::when(
        matches!(
            rule.what,
            Governed::OfPermanents {
                rule: vellum_card::PermanentRule::LethalDamageFromOneSource,
                ..
            }
        ),
        Capability::MarksDamageBySource,
    );
    if matches!(rule.what, Governed::TapOthersLandsForMana) {
        found |= Capability::RemembersMana.bit() | Capability::ManaReplacementOrder.bit();
    }
    // Life paid for mana is planned as a mana ability that takes only life is.
    if matches!(rule.what, Governed::PayLifeForMana { .. }) {
        found |= Capability::PricedMana.bit() | Capability::LifeOrUnlimitedMana.bit();
    }
    found
}

/// Adds to `moves` the graveyard arrivals that the "for the first time each turn" triggers of
/// `def` count ([`vellum_card::Trigger::first_arrivals`]), each once.
pub(super) fn add_first_arrivals(
    def: &vellum_card::CardDef,
    moves: &mut Vec<vellum_card::ZoneMoves>,
) {
    let abilities = (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    for cards in abilities
        .filter(|ability| ability.limit() == vellum_card::Limit::FirstTimeEachTurn)
        .filter_map(|ability| ability.trigger()?.first_arrivals())
    {
        let counted = vellum_card::ZoneMoves::put_into_graveyard(cards, None);
        if !moves.contains(&counted) {
            moves.push(counted);
        }
    }
}

/// Adds to `discarded` the card filters by which the "for the first time each turn" discard
/// triggers of `def` count discards ([`vellum_card::Trigger::first_discards`]), each once.
pub(super) fn add_first_discards(
    def: &vellum_card::CardDef,
    discarded: &mut Vec<vellum_card::Filter>,
) {
    let abilities = (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    for &cards in abilities
        .filter(|ability| ability.limit() == vellum_card::Limit::FirstTimeEachTurn)
        .filter_map(|ability| ability.trigger()?.first_discards())
    {
        if !discarded.contains(&cards) {
            discarded.push(cards);
        }
    }
}

/// Registers per-turn tallies required by "for the first time each turn" triggers on batched
/// discards, creating tokens, cycling, investigating, surveilling and attacking with enough power, and
/// by triggers on the nth die of a turn, so games without those triggers allocate
/// nothing.
pub(super) fn first_time_tallies(
    ability: &Ability,
    reads: &mut Vec<(crate::trackers::Count, vellum_card::Span)>,
) {
    // "Whenever you roll your third die each turn" reads how many dice were rolled.
    let ordinal = ability
        .trigger()
        .is_some_and(|trigger| matches!(trigger.event, vellum_card::TriggerEvent::RolledNthDie(_)));
    let dice = (
        crate::trackers::Count::DiceRolled,
        vellum_card::Span::ThisTurn,
    );
    if ordinal && !reads.contains(&dice) {
        reads.push(dice);
    }
    if ability.limit() != vellum_card::Limit::FirstTimeEachTurn {
        return;
    }
    let Some(trigger) = ability.trigger() else {
        return;
    };
    let count = if ability.first_attack_with_power().is_some() {
        crate::trackers::Count::AttackedPowerEarlierCombats
    } else if trigger.batched
        && trigger.event == vellum_card::TriggerEvent::Discards
        && trigger.first_discards().is_none()
    {
        crate::trackers::Count::CardsDiscarded
    } else if trigger.is_any_tokens() {
        crate::trackers::Count::TokensMade
    } else if trigger.event == vellum_card::TriggerEvent::Cycles {
        crate::trackers::Count::CardsCycled
    } else if let vellum_card::TriggerEvent::Acts(acts) = trigger.event
        && let Some(count) = [vellum_card::Act::Investigate, vellum_card::Act::Surveil]
            .into_iter()
            .find(|&act| acts.is_only(act))
            .and_then(crate::trackers::Count::of_act)
    {
        count
    } else {
        return;
    };
    let pair = (count, vellum_card::Span::ThisTurn);
    if !reads.contains(&pair) {
        reads.push(pair);
    }
}

//! The changes to what spells cost that resolved effects make for a player, as "Face-down spells
//! you cast this turn cost {1} less to cast." does.
//!
//! Implements: none. Reads the amount such a change starts with, and adds up the entries.

use vellum_card::{
    Amount, ChosenKind, Face, Filter, Governed, Named, Objects, RuleChange, SpellCost,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::layout::Layout;
use vellum_kernel::rule_changes::Rules;

use super::super::rule_change::{Spelled, accepts_through, total_after};
use super::super::settled_protection;
use super::changes::CostChanges;
use super::counted::affinity;
use super::{cast_from_its_zone, would_be_the_nth};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::state::State;
use crate::table::GameTable;

/// Adds the changes that the effects which started `rules` for `player` make to what casting
/// `spell` with `face` costs. Each effect counts, so two that each say "cost {1} less" take {2}
/// off (see [CR 601.2f]): "If multiple cost reductions apply, the player may apply them in any
/// order." None reads the object that started it: the card table refuses one that does.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn add<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
    changes: &mut CostChanges,
) {
    for (id, by, words) in s.started_rules_worded(player, rules) {
        let Governed::SpellCosts { spells, change, .. } = t.rule(id).what else {
            unreachable!("a rule change about what a spell costs");
        };
        // "Spells with the chosen name": the effect keeps the name in place of an amount, so two
        // effects keep two names and each takes its own {1} off (see CR 611.2a).
        let accepted = if matches!(spells, Filter::Chosen(ChosenKind::CardName)) {
            ChosenValue::<L>::of_x(ChosenKind::CardName, by)
                .and_then(|value| value.card_name(t))
                .is_some_and(|name| face.name == name)
        } else {
            accepts_through(spells, face, spelled, x, &words)
        };
        if accepted
            && cast_from_its_zone(s, t, player, spell, spells)
            && would_be_the_nth(s, t, id, player)
        {
            // Undaunted counts the caster's opponents now, those still in the game (see CR
            // 702.125a and see CR 702.125b), and affinity the caster's permanents. Any other amount
            // was read as the effect began.
            let by = if change == SpellCost::NextUndaunted {
                s.opponents_of(player).count()
            } else if let SpellCost::NextAffinity(permanents) = change {
                affinity(s, t, player, permanents)
            } else {
                by
            };
            changes.add(change, by);
        }
    }
}

/// The amount that `rule` counts, if it counts one, for the effect of `run` that starts it now:
/// what it takes off what spells cost ("cost {X} less to cast, where X is the amount of life you
/// lost this turn"), or the mana value of the spells it stops ("spells with the same mana value
/// as that spell"), or the number of the card name just chosen, whose spells or lands it stops
/// ([`Named::SpellChosen`]), or the spells that its controller may have cast this turn in all
/// ([`Governed::MoreSpellsThisTurn`]), or the seat of the opponent whose cards a player may play
/// ([`Governed::PlayFromHandOf`]), or the colors or the player that a player gains protection from
/// ([`Governed::PlayerProtection`]), or the number that the creatures it stops from blocking are
/// compared with ("with power less than or equal to that number"), or the mana that each creature
/// blocking costs ([`Governed::BlockCostBy`]). A mana value is read of a spell that has left the stack as it last was. Whatever happens
/// later, the effect keeps this amount (see [CR 608.2h]): "If an
/// effect requires information from the game (such as the number of creatures on the battlefield),
/// the answer is determined only once, when the effect is applied."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(in super::super) fn amount<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &RuleChange,
) -> Result<Option<u32>, Full> {
    // The name chosen earlier in the same resolution, as `ChosenValue::x` numbers it, which a ban
    // or a change of cost keeps in place of an amount.
    if let Governed::CastNamed(Named::SpellChosen)
    | Governed::PlayLandsNamed(Named::SpellChosen)
    | Governed::SpellCosts {
        spells: Filter::Chosen(ChosenKind::CardName),
        ..
    } = rule.what
    {
        return Ok(Some(u32::from(run.chosen_name_number()) + 1));
    }
    let amount = if let Governed::SpellCosts {
        change: SpellCost::LessBy(amount) | SpellCost::NextLessBy(amount),
        ..
    } = rule.what
    {
        *amount
    } else if let Governed::AttackCostAnywhereBy(amount) | Governed::BlockCostBy(amount) = rule.what
    {
        *amount
    } else if let Governed::MoreSpellsThisTurn(more) = rule.what {
        let you = run.resolution().entry.controller();
        let table = run.game().table;
        return Ok(Some(total_after(run.state(), table, you, more)));
    } else if let Governed::PlayOpponentLibraryTop { opponent, .. }
    | Governed::PlayFromHandOf { opponent }
    | Governed::CastOnceFromGraveyardOf {
        player: opponent, ..
    } = rule.what
    {
        // The seat of the player whose library, hand or graveyard it is, which
        // `casting::legal::their_library`, `casting::legal::their_hand` and
        // `casting::graveyard::theirs` read.
        return Ok(run.one(opponent).map(|player| u32::from(player.get()) + 1));
    } else if let Governed::ChooseBlocks(chooser) | Governed::ChooseAttackers(chooser) = rule.what {
        // The seat of the player who chooses, which `combat::defenders` reads.
        return Ok(run.one(chooser).map(|player| u32::from(player.get()) + 1));
    } else if let Governed::CantAttackMatchingPlaneswalkers { attackers, .. } = rule.what {
        // The seat of the player whose creatures they are, which `combat::unattackable` reads.
        return Ok(run.one(attackers).map(|player| u32::from(player.get()) + 1));
    } else if let Governed::AttackPlayer(attacked) = rule.what {
        // The seat of the player who can't be attacked, which `combat::attackable` reads.
        return Ok(run.one(attacked).map(|player| u32::from(player.get()) + 1));
    } else if let Governed::PlayerProtection(from) = rule.what {
        // The colors or the player, which `replacement::protection` reads.
        return Ok(settled_protection::kept_number(run, from));
    } else if let Governed::CastSpells(filter) = rule.what
        && filter.is_mana_value_of_that_spell()
    {
        Amount::ManaValue(Objects::TriggeredOn)
    } else if (rule.what.started_group()).is_some_and(|filter| {
        matches!(
            filter.chosen_kind(),
            Some(ChosenKind::CreatureType | ChosenKind::Parity)
        )
    }) {
        // The type or parity chosen earlier in the same resolution, which the filter reads as X.
        return Ok(Some(run.chosen_value().map_or(0, ChosenValue::x)));
    } else if let Some(amount) =
        (rule.what.started_group()).and_then(|filter| filter.reads_amount())
    {
        *amount
    } else {
        return Ok(None);
    };
    run.scene().count_amount(amount).map(Some)
}

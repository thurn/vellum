//! Selects the smallest state layout that can play a scenario.

use std::borrow::Borrow;
use std::sync::Arc;

use vellum_engine::card::{Effect, Modification};
use vellum_engine::table::Capability;
use vellum_engine::{CardTable, GameTable, Large, LargeCardIx, Profile, State};

use super::{Slots, arrange, large, setup_failure, table, table_shared};
use crate::{Failure, Scenario};

/// Starts in Small if the deal fits, the cards cannot start a subgame, none records the mana
/// spent on an ability's X, which only Large holds ([`Capability::SpentOnX`]), none reads
/// the life paid to activate an ability, kept in the same record
/// ([`Capability::ReadsActivationLife`]), none adds more
/// restricted mana than Small's pool holds, none has assist, whose undone casts need the state
/// before them, which only Large keeps ([`State::keep_before_cast`]), none draws a target at random
/// that may change what it costs, which may be undone too, none counts the name
/// stickers on itself, whose changed name only Large remembers once it leaves, none sets a name in
/// a game that compares names, for the same reason, and none changes a
/// power or toughness past Small's numbers ([`Modification::ModifyPtLarge`]), and the game has
/// no teams, which only Large records. A game in a
/// session widens into Large as it runs out of room; a scenario starts there, so it can inspect
/// decisions in a subgame, after an activation that records mana or after such a change.
pub fn with_layout<T, Context>(
    cards: &'static CardTable,
    scenario: &Scenario,
    slots: Slots,
    context: Context,
    small: impl FnOnce(GameTable, State, Context) -> Result<T, Failure>,
    large: impl FnOnce(GameTable, State<Large>, Context) -> Result<T, Failure>,
) -> Result<T, Failure> {
    play_with_layout(
        table(cards, scenario)?,
        scenario,
        slots,
        context,
        small,
        large,
    )
}

/// Plays on the same table as another scenario with identical decklists, dealing and arranging
/// a fresh state. Oracle snapshots, traces and mutant comparisons repeatedly open such games.
pub(crate) fn with_shared_layout<T, Context>(
    cards: &'static CardTable,
    scenario: &Scenario,
    slots: Slots,
    context: Context,
    small: impl FnOnce(Arc<GameTable>, State, Context) -> Result<T, Failure>,
    large: impl FnOnce(Arc<GameTable>, State<Large>, Context) -> Result<T, Failure>,
) -> Result<T, Failure> {
    play_with_layout(
        table_shared(cards, scenario)?,
        scenario,
        slots,
        context,
        small,
        large,
    )
}

fn play_with_layout<T, Table: Borrow<GameTable>, Context>(
    table: Table,
    scenario: &Scenario,
    slots: Slots,
    context: Context,
    small: impl FnOnce(Table, State, Context) -> Result<T, Failure>,
    large: impl FnOnce(Table, State<Large>, Context) -> Result<T, Failure>,
) -> Result<T, Failure> {
    let t = table.borrow();
    let seed = scenario.setup.seed;
    if !has_subgame_card(t)
        && !t.can_either(Capability::SpentOnX, Capability::ReadsActivationLife)
        && !t.can(Capability::Assist)
        && !has_large_change(t)
        && !draws_priced_target(t)
        && scenario.setup.teams.is_none()
        && !large::overfills_the_pool(t)
        && !large::keeps_names(t)
        && !large::counts_own_stickers(t)
        && !large::compares_set_names(t)
        && let Ok(s) = State::new(t, seed, Profile::EXACT)
    {
        let s = arrange(t, s, scenario, slots)?;
        small(table, s, context)
    } else {
        let s = State::<Large>::deal(t, seed, Profile::EXACT)
            .map_err(|error| setup_failure(scenario, error.to_string()))?;
        let s = arrange(t, s, scenario, slots)?;
        large(table, s, context)
    }
}

fn has_subgame_card(table: &GameTable) -> bool {
    table.indices::<LargeCardIx>().any(|card| {
        table.def(card).faces.iter().any(|face| {
            face.abilities
                .iter()
                .any(vellum_engine::card::Ability::starts_subgame)
        })
    })
}

/// Whether a card has a target drawn at random in a game whose costs may depend on targets
/// ([`vellum_engine::cost_awaits_draw`]).
fn draws_priced_target(table: &GameTable) -> bool {
    table.can_either(
        Capability::PricesByTargets,
        Capability::AbilityCostReduction,
    ) && table.indices::<LargeCardIx>().any(|card| {
        (table.def(card).faces.iter())
            .flat_map(|face| face.abilities.iter().chain(face.grants))
            .any(|ability| match ability.targets_or_modes() {
                Ok(specs) => specs.iter().any(|spec| spec.random),
                Err(modal) => (modal.modes.iter())
                    .flat_map(|mode| mode.targets)
                    .any(|spec| spec.random),
            })
    })
}

fn has_large_change(table: &GameTable) -> bool {
    let large = |parts: &[Modification]| {
        (parts.iter()).any(|part| matches!(part, Modification::ModifyPtLarge(..)))
    };
    table.indices::<LargeCardIx>().any(|card| {
        let faces = table.def(card).faces;
        (faces.iter().flat_map(|face| face.abilities.iter().chain(face.grants))).any(|ability| {
            ability.layer().is_some_and(|layer| large(layer.modifications))
                || ability.data_effects().any(|effect| {
                    effect.any(&|effect| {
                        matches!(effect, Effect::Modify { modifications, .. } if large(modifications))
                    })
                })
        })
    })
}

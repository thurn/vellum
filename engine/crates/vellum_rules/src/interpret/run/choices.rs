//! The choices of [`vellum_card::ChoiceEffect`]: a creature type chosen in secret, which the
//! source remembers and a cost reveals later, and up to one permanent for each player.
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{ChoiceEffect, ChosenKind, CostAction, Filter, Players, Prompt, Subtype};
use vellum_kernel::chosen::ChosenValue;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::state::StackEntry;
use crate::table::GameTable;

/// Carries out an [`Effect::Choice`](vellum_card::Effect::Choice). Out of line: a game without a
/// card that chooses so never comes here.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    choice: ChoiceEffect,
) -> Result<Outcome<L>, Stop> {
    match choice {
        ChoiceEffect::ChooseSecretly { kind, among } => secretly(run, kind, among),
        ChoiceEffect::ChooseForEachPlayer {
            players,
            among,
            prompt,
        } => for_each_player(run, players, among, prompt),
    }
}

/// "Then secretly choose Human, Merfolk, or Goblin." The controller chooses as the instruction
/// is reached (see CR 608.2d) and the source remembers it for them alone. No event tells the
/// other players what was chosen. A source that has left has nothing to remember a choice, and
/// no ability could read one, so nothing is asked.
fn secretly<L: Layout>(
    run: &mut Run<'_, '_, L>,
    kind: ChosenKind,
    among: &'static [Subtype],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let source = (run.scene().source()).filter(|&source| run.state().permanent(source).is_some());
    let Some(source) = source else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let t = game.table;
    let offered = |n| (t.subtypes().subtype(n)).is_some_and(|subtype| among.contains(&subtype));
    let prompt = Prompt::new(kind.purpose());
    let about = Bitboard::single(source.slot);
    let value = choices::catalog_among(game, resolution, you, kind, prompt, about, offered)?;
    game.state.choose_secretly(source.slot, value, you)?;
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

/// "For each player, [act on] up to one nonbasic land that player controls": the ability's
/// controller makes every choice (see [CR 608.2d]): "the player announces these while applying
/// the effect." One question for each player who controls such a permanent, in turn order from
/// the active player. The outcome is every permanent chosen, for the next instruction to act on
/// at once.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
fn for_each_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    prompt: Prompt,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let permanents = run.state().permanents().slots();
    let candidates = run.scene().passing(permanents, among);
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let theirs = candidates.filter(|slot| run.state().controller(slot) == player);
        if theirs.is_empty() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let picked = resolution.described_by(among, |resolution| {
            choices::pick_or_end(game, resolution, you, theirs, prompt)
        })?;
        if let Some(slot) = picked {
            chosen.insert(slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), chosen))
}

/// The value the cost of the activated ability `entry` revealed
/// ([`CostAction::RevealChoice`]), which its X keeps while it is on the stack and after.
#[cold]
#[inline(never)]
pub(super) fn revealed<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<ChosenValue<L>> {
    let ability = entry.ability_in(t)?;
    if !ability.cost().does(CostAction::RevealChoice) {
        return None;
    }
    let x = vellum_kernel::UnsignedNumber::to_u32_saturating(entry.x);
    ChosenValue::of_x(ChosenKind::CreatureType, x)
}

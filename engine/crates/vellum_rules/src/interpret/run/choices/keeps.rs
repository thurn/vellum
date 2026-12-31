//! Keeping as many permanents or cards as an amount says, and losing the rest
//! ([`vellum_card::ChoiceEffect::KeepAmountSacrificeRest`],
//! [`vellum_card::ChoiceEffect::KeepInHandDiscardRest`],
//! [`vellum_card::ChoiceEffect::ChooseParty`] and
//! [`vellum_card::ChoiceEffect::PhaseOutUnchosen`]).
//!
//! Implements: none. Delegates APNAP order, discard, phasing, and sacrifice rules to their owning modules.

use vellum_card::{Amount, Filter, Objects, Players, Prompt, Purpose, Types};
use vellum_kernel::event::Event;

use crate::actions::discard;
use crate::actions::sacrifice::{self, KeepLimit};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::{layers, rule_change};
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::objects::phasing;
use crate::state::{Zone, ZoneKey};

/// "Each player chooses a number of permanents they control equal to [count], then sacrifices
/// the rest."
#[cold]
#[inline(never)]
pub(super) fn permanents<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    among: Filter,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let limit = Some(KeepLimit::Exactly(count));
    sacrifice::keep_from(run, players, (among, among), (&[], false), limit)
}

/// "Each player chooses a party from among creatures they control, then sacrifices the rest."
#[cold]
#[inline(never)]
pub(super) fn party<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    const CREATURE: Filter = Filter::Types(Types::CREATURE);
    let limit = Some(KeepLimit::Party);
    sacrifice::keep_from(run, players, (CREATURE, CREATURE), (&[], false), limit)
}

/// "Starting with you, each player chooses up to [keep] permanents they control. All permanents
/// other than [except] that weren't chosen this way phase out." Every player, in turn order from
/// the ability's controller, may choose fewer, or none, and sees what was chosen before (see CR
/// 101.4). Nothing phases out until all of them have chosen, and then everything does at once.
#[cold]
#[inline(never)]
pub(super) fn phase_out_unchosen<L: Layout>(
    run: &mut Run<'_, '_, L>,
    keep: u8,
    except: Objects,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let source_controller = run.resolution().entry.controller();
    let mut chosen = Bitboard::EMPTY;
    let state = run.state();
    for player in state.players_in_turn_order_from(run.you(), state.players()) {
        let state = run.state();
        let theirs = (state.permanents().slots()).filter(|slot| state.controller(slot) == player);
        let (game, resolution) = run.resolving();
        let kept = sacrifice::keep_up_to(game, resolution, player, theirs, keep)?;
        for slot in kept.one_per_stack().sorted(|slot| slot) {
            game.sink.note(Event::PermanentAffected {
                object: game.state.object_ref(slot),
                controller: player,
                source_controller,
                impact: None,
            });
        }
        chosen |= kept;
    }
    // Read after the choices, since choosing one token of a stack gives it a slot of its own.
    let kept = chosen | run.scene().objects(except);
    let state = run.state();
    let rest = state.permanents_in(state.permanents().slots() & !kept);
    Ok(phasing::phase_out(run, rest)?)
}

/// "Choose [count] cards in your hand and discard the rest." In turn order each player chooses
/// the cards to keep, then all the others are discarded at the same time (see CR 101.4).
#[cold]
#[inline(never)]
pub(super) fn hand<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    run.noting_discards(|run| {
        let you = run.you();
        let mut lost = Bitboard::EMPTY;
        for player in run.in_turn_order(players) {
            let state = run.state();
            let hand = state.only_cards(state.zone(ZoneKey::Of(player, Zone::Hand)));
            if state.unstacked(hand).count() <= count
                || rule_change::cant_cause_discard(run.state(), run.scene().t, player, you)
            {
                continue;
            }
            let mut kept = Bitboard::EMPTY;
            for left in (1..=count).rev() {
                let prompt = Prompt::new(Purpose::KeepExactly)
                    .count(u16::try_from(count).unwrap_or(u16::MAX))
                    .most(u16::try_from(left).unwrap_or(u16::MAX));
                let (game, resolution) = run.resolving();
                // Recorded as the card and not its place in the hand, which the other players
                // don't know.
                let offered = hand & !kept;
                kept.insert(choices::pick_shown(
                    game, resolution, player, offered, prompt,
                )?);
            }
            lost |= hand & !kept;
        }
        discard::discard_batch(run, lost)
    })
}

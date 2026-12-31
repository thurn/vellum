//! Connive ([CR 701.50]).
//!
//! [CR 701.50]: https://yawgatog.com/resources/magic-rules/#R70150

use vellum_card::{Act, Amount, Objects, Players, Prompt, Purpose, Types};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::actions::discard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::acting;
use crate::replacement::event::EventKind;
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::{CounterKind, ObjectRef, Zone};
use crate::zones::{
    counters::{self, Putter},
    drawing,
    tokens::stack,
};

/// [`KeywordEffect::Connive`](vellum_card::KeywordEffect::Connive) ([CR 701.50a]): "Certain
/// spells and abilities instruct a permanent to connive. To do so, that permanent's controller
/// draws a card, then discards a card. If a nonland card is discarded this way, that player
/// puts a +1/+1 counter on the conniving permanent."
///
/// Connive N ([CR 701.50d]): "To have a permanent connive N, the permanent's controller draws N
/// cards, discards N cards, then puts a number of +1/+1 counters on the permanent equal to the
/// number of nonland cards discarded this way." A count of zero does nothing ([CR 701.50e]):
/// "If a permanent would connive 0, no connive event occurs."
///
/// A permanent that has left the battlefield still connives ([CR 701.50b]): "If a permanent is
/// no longer on the battlefield as an effect instructs it to connive, its last known
/// information is used to determine which object connived and who controlled it." This is so
/// of the ability's own source ([`Objects::This`]) and of what it triggered on
/// ([`Objects::TriggeredOn`]), and no counter is put on it. A permanent that left before a
/// reflexive or delayed ability was made kept no such information, and is taken to be the
/// resolving controller's, as [explore](crate::actions::explore) does.
///
/// A phased-out permanent keeps its identity, but "it's treated as though it's not on the
/// battlefield" (see [CR 702.26d]). Read the reference the ability kept even if the permanent
/// never changed zones, so its last controller still draws and discards.
///
/// Several permanents connive one at a time ([CR 701.50c]): "If multiple permanents are
/// instructed to connive at the same time, the first player in APNAP order who controls (or,
/// in the case of a permanent no longer on the battlefield, last controlled; see rule
/// 701.50b) one or more of those permanents chooses one of them and it connives. Then this
/// process is repeated for each remaining instruction to connive." A player with several left
/// picks the next one, which draws, discards and gets its counters before the next pick; the
/// last is not asked for. Each token of a stack connives on its own, split off it in turn, so
/// the order picked doesn't change how often they connive. The outcome is the permanents that
/// connived.
///
/// Effects that have a player draw first do so once before each permanent connives
/// ([`acting::draws_before_conniving`]), and an ability that triggers on conniving
/// ([`Act::Connives`]) triggers once all of it is done.
///
/// [CR 701.50a]: https://yawgatog.com/resources/magic-rules/#R70150a
/// [CR 701.50b]: https://yawgatog.com/resources/magic-rules/#R70150b
/// [CR 701.50c]: https://yawgatog.com/resources/magic-rules/#R70150c
/// [CR 701.50d]: https://yawgatog.com/resources/magic-rules/#R70150d
/// [CR 701.50e]: https://yawgatog.com/resources/magic-rules/#R70150e
/// [CR 702.26d]: https://yawgatog.com/resources/magic-rules/#R70226d
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let n = run.scene().amount(count)?;
    if n.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let scene = run.scene();
    let named = scene.objects(objects) & run.state().in_zone(Zone::Battlefield);
    if named.is_empty() {
        let missing = if objects == Objects::This {
            scene.subject.of.source
        } else if objects == Objects::TriggeredOn {
            scene.subject.info.object
        } else {
            scene.departed(objects)
        };
        if let Some(conniver) = missing {
            let row = run.state().last_known(conniver);
            let player = row.map_or(run.you(), |row| row.derived.controller);
            let (game, resolution) = run.resolving();
            connive(game, resolution, player, conniver, n)?;
        }
    }
    let mut instructed = named;
    for player in run.in_turn_order(Players::EachPlayer) {
        let state = run.state();
        let mut theirs = named.filter(|slot| state.controller(slot) == player);
        loop {
            let (game, resolution) = run.resolving();
            theirs &= game.state.in_zone(Zone::Battlefield);
            let slot = match theirs.one_per_stack().sole() {
                Some(slot) => stack::split_one(game.state, game.sink, slot)?,
                None if theirs.is_empty() => break,
                None => {
                    let prompt = Prompt::new(Purpose::Choose).most(1);
                    choices::pick(game, resolution, player, theirs, prompt)?
                }
            };
            // A token split off a stack leaves the rest of the stack still to connive.
            theirs.remove(slot);
            instructed.insert(slot);
            let conniver = game.state.object_ref(slot);
            connive(game, resolution, player, conniver, n)?;
        }
    }
    Ok(Outcome::acted_on(run.state(), instructed))
}

/// `player` draws `n` cards, discards `n` cards, and puts a +1/+1 counter on `conniver` for
/// each nonland card discarded, if it is still on the battlefield. Then it has connived.
fn connive<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    conniver: ObjectRef<L>,
    n: L::Count,
) -> Result<(), Stop> {
    for (seat, cards) in acting::draws_before_conniving(game, conniver, player)? {
        drawing::draw(game, seat, cards)?;
    }
    drawing::draw(game, player, n)?;
    let discarded = discard::discard_cards(game, resolution, player, n.to_u32_saturating())?;
    // A card in a graveyard has its front face's characteristics (see CR 712.6a).
    let nonland = discarded.filter(|slot| {
        !game
            .state
            .copiable(slot)
            .types(game.table)
            .contains(Types::LAND)
    });
    let nonland = game.state().unstacked(nonland).count();
    if nonland != 0
        && let Some(permanent) = game.state().permanent(conniver)
    {
        let counters_count = L::Count::saturating_from_usize(nonland as usize);
        // Conniving is an effect's instruction, so an effect puts the counters.
        counters::add(
            game,
            permanent,
            CounterKind::PlusOne,
            counters_count,
            Putter::effect(player),
        )?;
    }
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        trigger::permanent_acted(game.state, game.table, player, Act::Connives, conniver)?;
    }
    Ok(())
}

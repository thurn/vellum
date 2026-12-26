//! Creating a token attached to an object, or to each of several, as a Role is created
//! (see CR 303.7).

use vellum_card::{CardDef, Objects, Players, Prompt, Purpose};

use crate::card::Stop;
use crate::continuous::layers;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::zones::tokens;

/// [`KeywordEffect::CreateAttached`](vellum_card::KeywordEffect::CreateAttached): "[Player]
/// creates a [token] attached to [object]". The Aura enters attached to the object, which the
/// effect specifies, so nobody chooses what it enchants and it is no target (see CR 303.4f):
/// hexproof and shroud allow it. If the object has left the battlefield, or the Aura could not
/// legally enchant it, the token is not created (see CR 303.4i), as Monstrous Rage's rulings
/// say.
///
/// When the instruction names several objects, one token is created attached to each, all in one
/// event (see CR 608.2f), so "whenever one or more tokens you control enter" triggers once.
///
/// If an effect such as Doubling Season's makes the player create several Roles on an object at
/// once, the player chooses which to keep, as Monstrous Rage's rulings say: that one takes the
/// latest of their timestamps (see CR 613.7m, which orders a player's own simultaneous
/// timestamps by that player's choice through CR 101.4), so the Role state-based action puts the
/// others into the graveyard (see CR 704.5z). The outcome is the tokens created.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    token: &'static CardDef,
    to: Objects,
) -> Result<Outcome<L>, Stop> {
    let hosts = hosts(run, to)?;
    if hosts.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let by = run.in_turn_order(players);
    let (game, resolution) = run.resolving();
    let what = tokens::predefined(game.table, token);
    let created = tokens::create_on_each(game, by, what, &hosts)?;
    if created.count() > 1 {
        // An effect may have had another player create them.
        for player in (game.state).players_in_turn_order(game.state.players()) {
            for &host in &hosts {
                // Ordering the Roles of the host before left the characteristics to derive again.
                layers::refresh(game.state, game.table, game.sink)?;
                let state = &*game.state;
                let made = created.filter(|slot| {
                    let on_host = state.object(slot).attached_to() == Some(host);
                    on_host && state.controller(slot) == player
                });
                if made.count() < 2 {
                    continue;
                }
                let prompt = Prompt::new(Purpose::Choose).most(1);
                let kept = choices::pick(game, resolution, player, made, prompt)?;
                let mut order = game.state.in_game_order(game.table, made)?;
                order.retain(|&slot| slot != kept);
                order.push(kept)?;
                game.state.order_timestamps(order.as_slice());
            }
        }
    }
    Ok(Outcome::acted_on(run.state(), created))
}

/// The permanents that `to` names, each token of a stack split off into a slot of its own, since
/// each gets a token attached to it. "It" names one object, even one in a stack of those that
/// entered with it.
fn hosts<L: Layout>(run: &mut Run<'_, '_, L>, to: Objects) -> Result<Vec<L::Slot>, Stop> {
    let named = run.permanents(to).slots().sorted(|slot| slot);
    let one = to == Objects::TriggeredOn;
    let game = run.game();
    let mut hosts = Vec::new();
    for slot in named {
        while !one && game.state.multiplicity(slot) > 1 {
            hosts.push(tokens::stack::split_one(game.state, game.sink, slot)?);
        }
        hosts.push(tokens::stack::split_one(game.state, game.sink, slot)?);
    }
    Ok(hosts)
}

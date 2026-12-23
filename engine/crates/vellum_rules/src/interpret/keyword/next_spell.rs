//! "The next spell you cast this turn can't be countered."
//!
//! The effect is an entry of the Effects store on the player until end of turn, which changes
//! nothing while it is there: a player is no spell. As the player's next spell becomes cast it takes
//! the entry off the player and starts [`CANT_BE_COUNTERED`] on itself ([`protect`]), so what
//! happens to that spell later reads it as any other spell that can't be countered.
//!
//! Implements: none. Whether a spell can be countered is `continuous::rule_change`'s (see
//! CR 701.6a).

use vellum_card::{CANT_BE_COUNTERED, Players};
use vellum_kernel::reference::Spell;

use crate::card::Stop;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration, State, Subject};
use crate::table::GameTable;

/// The game's number for [`CANT_BE_COUNTERED`].
fn rule(t: &GameTable) -> crate::state::RuleId {
    t.rule_id(&CANT_BE_COUNTERED)
        .expect("the card table numbers the rule change of every ability that protects a spell")
}

/// [`KeywordEffect::NextSpellCantBeCountered`](vellum_card::KeywordEffect::NextSpellCantBeCountered):
/// marks each player `players` names until end of turn. A player who is marked twice still
/// protects one spell.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().players(players);
    let (game, resolution) = run.resolving();
    let source = resolution.entry.card();
    for player in named.in_seat_order() {
        let change = Continuous::Rule(Subject::Player(player), rule(game.table));
        (game.state).start_effect(source, change, Duration::EndOfTurn)?;
    }
    Ok(run.outcome())
}

/// Moves the mark on `player`, if there is one, onto `spell`, which they are casting, as it
/// becomes cast (see CR 601.2i). It ends with the spell.
#[cold]
#[inline(never)]
pub(crate) fn protect<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    spell: Spell<L>,
) -> Result<(), Full> {
    let rule = rule(t);
    let Some(source) = s.take_rule_from(player, rule) else {
        return Ok(());
    };
    let change = Continuous::Rule(Subject::Object(spell.into()), rule);
    s.start_effect(source, change, Duration::Indefinite)
}

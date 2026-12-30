//! "Only creatures in the pile of their choice can attack this turn." and "Only creatures in the
//! chosen piles can block this turn." ([`Governed::OnlyTheseAttack`], [`Governed::OnlyTheseBlock`]):
//! restrictions (see CR 508.1c and see CR 509.1b) on every creature of the players whose creatures
//! were separated, but those of the piles chosen.
//!
//! Each such effect keeps the player and the piles in one entry ([`State::start_rule_among`]). So a
//! creature that arrives later, which is in no pile, is held back too, and so is every creature after
//! an empty pile was chosen.
//!
//! Implements: none. Reads restrictions of the declarations (CR 508.1c, CR 509.1b).

use vellum_card::{Governed, Objects, RuleChange};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Duration, Rules, State};

/// The creatures that `what` says can still be declared, if it says so of some.
pub(in crate::continuous) const fn creatures(what: &Governed) -> Option<Objects> {
    if let Governed::OnlyTheseAttack(creatures) | Governed::OnlyTheseBlock(creatures) = *what {
        Some(creatures)
    } else {
        None
    }
}

/// Starts `rule` for each of `players`, about all but the permanents that `creatures` names now. It
/// begins with none of them too.
#[cold]
#[inline(never)]
pub(in crate::continuous) fn begin<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    creatures: Objects,
    players: PlayerSet,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let id = (run.game().table.rule_id(rule)).expect("a rule change its ability names");
    let among = run.permanents(creatures);
    let source = run.resolution().entry.card();
    let by = run
        .resolution()
        .source()
        .and_then(|r| run.state().permanent(r));
    for player in players.in_seat_order() {
        let (game, _) = run.resolving();
        (game.state).start_rule_among(source, by, player, id, among, duration)?;
    }
    Outcome::of(Bitboard::EMPTY, 1)
}

/// Whether a resolved effect with one of `rules` for the controller of the permanent in `slot` leaves
/// it out. Each effect leaves out all but its own, so a creature must be among those of all.
/// A card anywhere else is no creature its controller could declare, and in a shared library or
/// graveyard has no controller to ask for (see [CR 108.4a](https://yawgatog.com/resources/magic-rules/#R1084a)):
/// "If anything asks for the controller of a card that doesn't have one".
#[inline]
pub(super) fn leaves_out<L: Layout>(s: &State<L>, slot: L::Slot, rules: Rules) -> bool {
    if !s.object(slot).on_battlefield() {
        return false;
    }
    let controller = s.controller(slot);
    let rules = s.started_rules_for(controller).common(rules);
    !rules.is_empty() && (s.rules_among(controller, rules)).any(|among| !among.contains(slot))
}

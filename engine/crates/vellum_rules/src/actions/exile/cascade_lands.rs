//! The land card a player may put onto the battlefield as they cascade
//! ([`vellum_card::Governed::LandDuringCascade`]), as Averna, the Chaos Bloom says.
//!
//! Implements: none. A step of cascade, whose rules are declared by the parent module.

use vellum_card::{Effect, Objects, Place, Players, Prompt, Purpose, PutOnto, Types};
use vellum_kernel::filter::is_for;
use vellum_kernel::rule_changes::RuleKind;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

use crate::state::{ObjectRef, Zone};

/// "Put a land card from among the exiled cards onto the battlefield tapped".
static PUT_TAPPED: Effect = Effect::PutOntoBattlefield(&PutOnto {
    objects: Objects::Those,
    under: Some(Players::You),
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
});

/// Offers `player`, whose cascade has just exiled `cards`, a land card among them for each ability
/// that lets them put one onto the battlefield, before they decide whether to cast the nonland card.
/// Each such ability works on its own (see CR 113.2c), so two of them offer two lands. A player who
/// takes none is not asked again. One test of the table in a game without such a card.
#[inline]
pub(super) fn offer<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: &[ObjectRef<L>],
) -> Result<(), Stop> {
    if (run.game().table.rules_of(RuleKind::LandDuringCascade)).is_empty()
        || !run.resolution().ability.is_cascade()
    {
        return Ok(());
    }
    offer_each(run, player, cards)
}

#[cold]
#[inline(never)]
fn offer_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: &[ObjectRef<L>],
) -> Result<(), Stop> {
    let game = run.game();
    let (s, t) = (&*game.state, game.table);
    let abilities = rule_change::makers(s, t, RuleKind::LandDuringCascade)
        .filter(|&(_, id, controller)| is_for(&t.rule(id).players, player, controller))
        .count();
    for _ in 0..abilities {
        let game = run.game();
        let (s, t) = (&*game.state, game.table);
        let lands: Bitboard<L::Slot> = (cards.iter())
            .filter(|&&card| s.is_current(card))
            .map(|card| card.slot)
            .filter(|&slot| {
                s.object(slot).zone() == Zone::Exile && s.types(t, slot).intersects(Types::LAND)
            })
            .collect();
        if lands.is_empty() {
            break;
        }
        let prompt = Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None);
        let (game, resolution) = run.resolving();
        let Some(land) = choices::pick_or_end(game, resolution, player, lands, prompt)? else {
            break;
        };
        run.carry_out_after(
            Outcome::acted_on(run.state(), Bitboard::single(land)),
            &PUT_TAPPED,
        )?;
        run.game().state.end_event();
    }
    Ok(())
}

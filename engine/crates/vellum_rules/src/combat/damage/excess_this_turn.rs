//! Which players had a creature or planeswalker dealt excess damage this turn, for
//! `vellum_card`'s `Condition::DealtExcessDamage`, and which permanents were dealt it, for
//! `Condition::ReceivedExcessThisTurn`. Both read `Count::ExcessDamaged`. A game with no card that asks notes nothing.
//!
//! Each source's damage is compared with what was lethal just before it, which counts the damage
//! that the sources before it dealt in the same event, so the parts of a combat or of a fight need
//! no total. Only deathtouch does ([`note_combat`]): with it, 1 damage is lethal whichever source
//! is dealt first.
//!
//! Implements: none. The damage module declares CR 120.10.

use vellum_card::{Ability, Condition, Keywords, Objects, Span, Types};
use vellum_kernel::memos::Met;
use vellum_kernel::stacks::TokenMultiplicity as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::excess;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{MatchedEvent, Recipient};
use crate::stack::trigger;
use crate::state::{Count, ObjectRef, State};
use crate::table::GameTable;

/// Whether a card of the game asks about excess damage dealt this turn: one load of the table.
#[inline]
pub(crate) fn asks(t: &GameTable) -> bool {
    t.tally_place(Count::ExcessDamaged, Span::ThisTurn)
        .is_some()
}

/// What damage has to be past to be excess, read before it is dealt, and whose permanent is dealt
/// it. Pass it to [`Watched::dealt`].
pub(super) struct Watched {
    player: Seat,
    most: u64,
}

impl Watched {
    /// Nothing in a game with no card that asks, or of a recipient that is neither a creature nor a
    /// planeswalker. A stack of tokens is dealt combat damage as several creatures, each with
    /// lethal damage of its own.
    #[inline]
    pub(super) fn before<L: Layout>(
        game: &Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        combat: bool,
    ) -> Option<Self> {
        if !asks(game.table) {
            return None;
        }
        Self::read(game, source, to, combat)
    }

    #[cold]
    #[inline(never)]
    fn read<L: Layout>(
        game: &Game<'_, L>,
        source: ObjectRef<L>,
        to: Recipient<L>,
        combat: bool,
    ) -> Option<Self> {
        let (s, t) = (&*game.state, game.table);
        let player = asked_of(s, t, to)?;
        let most = excess::lethal(s, t, source, to)?.amount;
        let tokens = match to {
            Recipient::Permanent(r) if combat && L::Multiplicity::SUPPORTED => {
                s.multiplicity(r.slot)
            }
            Recipient::Permanent(_) | Recipient::Player(_) => 1,
        };
        Some(Watched {
            player,
            most: most.saturating_mul(tokens),
        })
    }

    /// Notes for the permanent's controller, and of `to`, the permanent or the tokens of it that
    /// were dealt the damage, that `amount` was dealt, if some of it was excess.
    /// Nothing if nothing was `watched`.
    #[inline]
    pub(super) fn dealt<L: Layout>(
        watched: Option<Self>,
        game: &mut Game<'_, L>,
        to: Recipient<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        match watched {
            Some(watched) if amount.to_u64() > watched.most => {
                note(game.state, game.table, watched.player, to)
            }
            Some(_) | None => Ok(()),
        }
    }
}

/// The controller of `to`, if it is a creature or planeswalker.
fn asked_of<L: Layout>(s: &State<L>, t: &GameTable, to: Recipient<L>) -> Option<Seat> {
    let Recipient::Permanent(permanent) = to else {
        return None;
    };
    let slot = s.permanent(permanent)?.slot();
    (s.types(t, slot))
        .intersects(Types::CREATURE.union(Types::PLANESWALKER))
        .then(|| s.controller(slot))
}

/// Notes that the creature or planeswalker `to`, which `player` controls, was dealt excess damage.
#[cold]
#[inline(never)]
fn note<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    to: Recipient<L>,
) -> Result<(), Full> {
    if let Recipient::Permanent(permanent) = to
        && let Some(permanent) = s.permanent(permanent)
        && t.tallies().met().contains(&Met::ReceivedExcess)
    {
        s.note_met_by_all(t, permanent.slot(), Met::ReceivedExcess)?;
    }
    let noted = s.counted(t, Count::ExcessDamaged, Span::ThisTurn, player);
    if noted.is_zero() {
        s.count(t, Count::ExcessDamaged, player)?;
    }
    Ok(())
}

/// Notes the excess damage that several sources together dealt to `permanent`
/// ([`excess::Shared`]).
pub(super) fn note_shared<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: ObjectRef<L>,
) -> Result<(), Full> {
    if asks(t)
        && let Some(player) = asked_of(s, t, Recipient::Permanent(permanent))
    {
        note(s, t, player, Recipient::Permanent(permanent))?;
    }
    Ok(())
}

/// Notes the excess damage of a step's combat damage, `dealt` by each source to each recipient,
/// that only the total shows: a creature dealt more than 1 by several sources, one of them with
/// deathtouch (see [CR 120.4a]): "Any amount of damage greater than 1 is excess damage if the
/// source dealing that damage to a creature has deathtouch."
///
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
#[cold]
#[inline(never)]
pub(crate) fn note_combat<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    dealt: &[(ObjectRef<L>, Recipient<L>, L::Count)],
) -> Result<(), Full> {
    layers::rederive(s, t)?;
    for &(source, to, amount) in dealt {
        let (keywords, _) = super::source_abilities(s, t, source);
        if amount.is_zero() || !keywords.contains(Keywords::DEATHTOUCH) {
            continue;
        }
        let Recipient::Permanent(permanent) = to else {
            continue;
        };
        let total = (dealt.iter().filter(|part| part.1 == to))
            .fold(0_u64, |sum, part| sum.saturating_add(part.2.to_u64()));
        let tokens = if L::Multiplicity::SUPPORTED {
            s.multiplicity(permanent.slot)
        } else {
            1
        };
        if total > tokens
            && let Some(player) = asked_of(s, t, to)
            && s.types(t, permanent.slot).contains(Types::CREATURE)
        {
            note(s, t, player, to)?;
        }
    }
    Ok(())
}

/// Whether an ability that triggers on damage waits to be told whether its creature was dealt
/// excess damage: its whole intervening "if" is [`Condition::ReceivedExcessThisTurn`] of that
/// creature.
fn asks_of_its_creature(ability: &Ability) -> bool {
    matches!(
        ability.condition(),
        Some(Condition::ReceivedExcessThisTurn(Objects::TriggeredOn))
    )
}

/// Whether `ability` triggers, for now, on `e`, a part of the damage that several sources deal at once,
/// before all of it is dealt. All of it is one event (see CR 510.2): "all combat damage that's been
/// assigned is dealt simultaneously." So a later part can make the damage excess, and once all of it
/// is dealt [`withdraw_unexceeded`] takes back each ability whose creature was dealt none.
#[cold]
#[inline(never)]
pub(crate) fn awaits_the_rest<L: Layout>(
    s: &State<L>,
    ability: &Ability,
    e: &MatchedEvent<L>,
) -> bool {
    let (MatchedEvent::Damage { combat, .. } | MatchedEvent::DealtDamage { combat, .. }) = *e
    else {
        return false;
    };
    (combat || s.deals_at_once()) && asks_of_its_creature(ability)
}

/// Takes back the abilities that [`awaits_the_rest`] let trigger, of a creature that all the damage
/// together dealt no excess damage. Nothing has gone on the stack since (see CR 603.3).
#[cold]
#[inline(never)]
pub(crate) fn withdraw_unexceeded<L: Layout>(s: &mut State<L>, t: &GameTable) {
    if !t.tallies().met().contains(&Met::ReceivedExcess) {
        return;
    }
    for index in (0..s.triggers().len()).rev() {
        let waiting = &s.triggers()[index];
        let unexceeded = waiting.info.object.is_some_and(|dealt| {
            s.is_current(dealt) && !s.has_met_for_all(t, dealt.slot, Met::ReceivedExcess)
        });
        if unexceeded && asks_of_its_creature(trigger::ability(t, &waiting.of)) {
            s.take_trigger(index);
        }
    }
}

//! What an ability that names "the player or planeswalker it's attacking" records as it triggers on
//! one creature's attack or block ([`vellum_card::Recipients::AttackedBy`]), for a creature that
//! has left combat by the time the ability resolves. And the players that a declaration attacks, for
//! an ability that names "those players" ([`vellum_card::Players::YouAndAttacked`]).
//!
//! The trigger already holds the defending player (see CR 508.5), who is the player attacked. A
//! planeswalker or a battle attacked in their place is carried beside the creature.
//!
//! The combat module declares the rules of attacking (see CR 508.1b).
//!
//! Implements: CR 702.121a

use vellum_card::{Ability, Words};
use vellum_kernel::Number as _;

use super::subject::MatchSubject;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityRef, AttackTarget, PendingTrigger, State, TriggeredAbility};
use crate::table::Capability;

/// Has `pending` carry the planeswalker or battle that the creature it triggered on attacks, if
/// its effect names whom that creature attacks. A creature whose planeswalker has left combat
/// attacks nobody, which the creature itself carried in that place says. Its caller tests first
/// that a card of the game asks (`Capability::NamesAttacked`).
#[cold]
#[inline(never)]
pub(super) fn carry<L: Layout>(
    s: &mut State<L>,
    ability: &Ability,
    pending: &mut PendingTrigger<L>,
) -> Result<(), Full> {
    let Some(attacker) = pending.info.object.filter(|_| ability.names_attacked()) else {
        return Ok(());
    };
    let instead = match s.object(attacker.slot).attack_target() {
        Some(AttackTarget::Planeswalker(slot) | AttackTarget::Battle(slot)) => slot,
        Some(AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_)) => attacker.slot,
        Some(AttackTarget::Player(_)) | None => return Ok(()),
    };
    pending.info = s.carry_attacked(pending.info, instead)?;
    Ok(())
}

/// The players that the subject's creatures among `attackers` attack, as a number with a bit for the
/// seat of each: "you and those players each draw a card". It takes the place of the count of
/// attackers, so the players stay the ones attacked, whatever becomes of the creatures.
#[cold]
#[inline(never)]
pub(super) fn players<L: Layout>(
    subject: &MatchSubject<L>,
    attackers: Bitboard<L::Slot>,
    words: &Words,
) -> Result<L::Count, Full> {
    let s = subject.state;
    let mut seats = 0_u8;
    for player in s.players().in_seat_order() {
        let attacks = |slot| s.object(slot).attack_target() == Some(AttackTarget::Player(player));
        if attackers
            .any(|slot| attacks(slot) && subject.matches_attacker(s.object_ref(slot), *words))
        {
            seats |= 1 << player.index();
        }
    }
    L::Count::try_from_i64(seats.into()).ok_or(Full::here())
}

/// The number that an ability of `you` that triggered on one creature's attack carries: the
/// players attacked, if it counts them ([`count`]), and otherwise zero.
#[inline]
pub(super) fn counted<L: Layout>(
    subject: &MatchSubject<L>,
    of: &AbilityRef<L, TriggeredAbility>,
    you: Seat,
    attackers: Bitboard<L::Slot>,
) -> Result<L::Count, Full> {
    if subject.table.can(Capability::CountsPlayersAttacked)
        && super::ability(subject.table, of).counts_players_attacked()
    {
        return count(subject.state, you, attackers);
    }
    Ok(L::Count::ZERO)
}

/// How many distinct opponents `you` attacked with a creature among `attackers`, the creatures
/// declared this combat, for an ability that counts them ([`vellum_card::Amount::PlayersAttacked`]).
/// Melee is one ([CR 702.121a]): "“Melee” means “Whenever this creature attacks, it gets +1/+1 until
/// end of turn for each opponent you attacked with a creature this combat.”" A creature that attacks
/// a planeswalker or a battle attacks no player. The number is recorded as the ability triggers, so
/// it stays when a creature leaves combat or a player leaves the game.
///
/// [CR 702.121a]: https://yawgatog.com/resources/magic-rules/#R702121a
#[cold]
#[inline(never)]
fn count<L: Layout>(
    s: &State<L>,
    you: Seat,
    attackers: Bitboard<L::Slot>,
) -> Result<L::Count, Full> {
    let attacked = attackers
        .one_per_stack()
        .fold(PlayerSet::NOBODY, |mut set, slot| {
            if let Some(AttackTarget::Player(target)) = s.object(slot).attack_target()
                && s.are_opponents(target, you)
            {
                set.insert(target);
            }
            set
        });
    i64::try_from(attacked.in_seat_order().count())
        .ok()
        .and_then(L::Count::try_from_i64)
        .ok_or(Full::here())
}

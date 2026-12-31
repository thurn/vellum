//! The static abilities that keep damage from reducing a player's life total below a number
//! ([`Rewrite::DamageLifeFloor`]), of permanents and of emblems, and the effects of resolved
//! spells and abilities that say the same for a while.
//!
//! Such an ability replaces a result of the damage, the loss of life, and not the damage (see
//! [CR 120.4c]): "damage that's been dealt is processed into its results, as modified by
//! replacement effects that interact with those results". So lifelink, the abilities that trigger on
//! damage and the damage a commander has dealt all see the whole amount, and damage that can't be
//! prevented is no exception. It reads the life that all the damage dealt at one time has the
//! player lose and gain, as the second example of [CR 120.4d] does: "Worship's effect sees that the
//! damage event would not reduce the player's life total to less than 1, so Worship's effect is not
//! applied."
//!
//! The affected player chooses its order among other effects on the loss (see CR 616.1), and it is
//! chosen for them. It applies after the effects that multiply the loss, which leaves them the most
//! life, and before one that replaces a loss of all their life, which then has nothing to replace.
//!
//! Implements: none. The damage module declares the results of damage (see CR 120.3a).
//!
//! [CR 120.4c]: https://yawgatog.com/resources/magic-rules/#R1204c
//! [CR 120.4d]: https://yawgatog.com/resources/magic-rules/#R1204d

use vellum_card::{Ability, Replaced, Replacement, Rewrite};
use vellum_kernel::Number as _;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::condition_holds_for;
use crate::layout::Layout;
use crate::replacement::event::ReplacementKind;
use crate::replacement::lasting::each_lasting;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The life that damage has one player lose.
#[derive(Clone, Copy)]
pub(super) struct LifeLoss<L: Layout> {
    /// How much, before any replacement of the loss.
    pub(super) amount: L::Count,
    /// The most they may lose, if an ability in force says so ([`most_lost`]).
    pub(super) most: Option<i64>,
}

impl<L: Layout> LifeLoss<L> {
    pub(super) const NONE: Self = Self::of(<L::Count as vellum_kernel::Number>::ZERO);

    pub(super) const fn of(amount: L::Count) -> Self {
        Self { amount, most: None }
    }

    /// The loss `combined` of all the damage dealt at one time, where there is one, or else that of
    /// `player` to `amount` damage dealt alone.
    #[inline]
    pub(super) fn of_damage(
        combined: Option<Self>,
        game: &mut Game<'_, L>,
        player: Seat,
        amount: L::Count,
    ) -> Result<Self, Full> {
        if let Some(combined) = combined {
            return Ok(combined);
        }
        let most = if game.table.can(Capability::DamageLifeFloor) {
            most_lost(game, player, 0)?
        } else {
            None
        };
        Ok(Self { amount, most })
    }

    /// `life`, what is lost once the replacements of the loss applied, or the most that may be lost
    /// if that is less.
    #[inline]
    pub(super) fn at_most(self, life: L::Count) -> Result<L::Count, Full> {
        match self.most {
            Some(most) if life.to_i64() > most => {
                L::Count::try_from_i64(most).ok_or_else(Full::here)
            }
            _ => Ok(life),
        }
    }
}

/// The most life that damage dealt now may have `player` lose, where the same damage has them, and
/// the teammates who share their life total, gain `gained`: what leaves them the highest number an ability in force gives. None if there is no such
/// ability. One whose number their life total is already below doesn't apply, so it never raises the
/// total. Out of line: only a game with such a card asks.
#[cold]
#[inline(never)]
pub(super) fn most_lost<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    gained: i64,
) -> Result<Option<i64>, Full> {
    layers::refresh(game.state, game.table, game.sink)?;
    let (s, t) = (game.state(), game.table());
    let life = s.player(player).life().to_i64();
    let mut floor = None;
    each_floor(s, t, player, &mut |ability, n| {
        let n = i64::from(n);
        if n <= life {
            crate::coverage::hit(ability);
            floor = floor.max(Some(n));
        }
    });
    Ok(floor.map(|n| (life - n).saturating_add(gained)))
}

/// Calls `visit` for each ability in force that keeps damage from reducing the life total of
/// `player` below a number, with that number. Where a team shares its life total, damage to any of
/// them reduces it, so an ability about the total of one holds for all (see CR 810.9a). The
/// abilities are those of the permanents, then those of the emblems (see [CR 114.4]): "Abilities of emblems function in the command zone." Then those that resolved
/// spells and abilities started for a while (see CR 614.1a): "Effects that use the word 'instead'
/// are replacement effects."
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
fn each_floor<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    visit: &mut dyn FnMut(&'static Ability, u8),
) {
    let affected = s.sharing_totals(player);
    let floor = |r: &Replacement, holder| match *r {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::DamageLifeFloor(n),
        } if affected.any(|player| s.is_for(&players, player, holder)) => Some(n),
        _ => None,
    };
    let of_permanent = |slot, _: &Ability, r: &Replacement| floor(r, s.controller(slot));
    let kind = ReplacementKind::DamageLifeFloor;
    for (.., ability, n) in crate::replacement::replacements(s, t, kind, of_permanent) {
        visit(ability, n);
    }
    for holder in s.players().in_seat_order() {
        for (index, &card) in s.player(holder).emblems().iter().enumerate() {
            for ability in t.def(card).faces.iter().flat_map(|face| face.abilities) {
                if let Some(n) = ability.replacement().and_then(|r| floor(r, holder))
                    && let Some(emblem) = s.emblem_object(holder, index)
                    && condition_holds_for(s, t, emblem.slot, holder, ability)
                {
                    visit(ability, n);
                }
            }
        }
    }
    if s.has_lasting_replacements() {
        each_lasting(s, t, &mut |ability, replacement, holder| {
            if let Some(n) = floor(replacement, holder) {
                visit(ability, n);
            }
        });
    }
}

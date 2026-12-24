//! Emblems, and the object each is in the command zone (see [CR 114.1]): "Some effects put
//! emblems into the command zone. An emblem is a marker used to represent an object that has
//! one or more abilities, but usually no other characteristics."
//!
//! A player's list of emblems says which abilities work, in the order they got them. Each
//! emblem is also an object in [`Zone::Command`], so that an ability of an emblem has a source:
//! "this emblem deals 3 damage to any target" asks what color, card type and controller the
//! source of the damage has. An emblem is neither a card nor a token, nor anything a player can
//! target or move. A game in which nobody gets an emblem has neither.
//!
//! Implements: none. Stores each emblem and its object; `vellum_rules`' `zones::emblems` gives them.
//!
//! [CR 114.1]: https://yawgatog.com/resources/magic-rules/#R1141

use crate::bitboard::Bitboard;
use crate::event::Sink;
use crate::fixed::Full;
use crate::ids::{Seat, SlotId, SlotPlace};
use crate::layout::{Layout, Queue as _, Table as _};
use crate::state::{Object, ObjectRef, State, Zone};
use crate::zone::Place;

impl<L: Layout> State<L> {
    /// Gives a player an emblem
    /// (see [CR 114.2](https://yawgatog.com/resources/magic-rules/#R1142)): "'[Player] gets an
    /// emblem with [ability].' This means that [player] puts an emblem with [ability] into
    /// the command zone. The emblem is both owned and controlled by that player."
    ///
    /// The layer results are marked stale: a static ability of the emblem may change a
    /// permanent or a rule for players (see [CR 114.4]): "Abilities of emblems function in
    /// the command zone." A game gets few emblems, so the recompute this may cost for one
    /// with none is no cost to speak of, and a game without them does not come here.
    ///
    /// # Errors
    ///
    /// [`Full`] if the layout holds no more emblems for the player, or no more objects.
    ///
    /// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
    pub fn add_emblem(&mut self, player: Seat, card: L::Card) -> Result<(), Full> {
        let slot = L::Slot::pool()
            .find(|&slot| {
                let object = self.object(slot);
                object.zone() == Zone::Nowhere && object.incarnation() < u16::MAX
            })
            .ok_or(Full::here())?;
        self.player_mut(player).emblems.push(card)?;
        let incarnation = self.object(slot).incarnation();
        *self.object_mut(slot) = Object {
            card,
            owner: Some(player),
            base_controller: player,
            incarnation,
            ..Object::EMPTY
        };
        self.move_object(&mut Sink::off(), slot, Zone::Command, Place::Top)?;
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// Replaces a player's emblem `from` with `to` in its place among their emblems, so the
    /// order of their emblems' triggers and their hash stay as they were: the Ring's emblem
    /// gaining its next ability as the Ring tempts them again (see CR 701.54c). It stays the
    /// same object. The layer results are marked stale, as [`State::add_emblem`] marks them.
    ///
    /// # Panics
    ///
    /// If the player has no emblem `from`.
    #[cold]
    #[inline(never)]
    pub fn replace_emblem(&mut self, player: Seat, from: L::Card, to: L::Card) {
        let emblems = self.player(player).emblems();
        let at = emblems.iter().position(|&card| card == from);
        let at = at.expect("the emblem being replaced");
        if let Some(object) = self.emblem_object(player, at) {
            self.object_mut(object.slot).card = to;
        }
        self.player_mut(player).emblems.as_mut_slice()[at] = to;
        self.flags.derived_dirty = true;
    }

    /// The object that is `player`'s emblem `index` ([`crate::Player::emblems`]): the source of
    /// its abilities. Of several emblems with the same abilities, each is another object.
    #[cold]
    #[inline(never)]
    pub fn emblem_object(&self, player: Seat, index: usize) -> Option<ObjectRef<L>> {
        let emblems = self.player(player).emblems();
        let card: L::Card = *emblems.get(index)?;
        let earlier = emblems[..index].iter().filter(|&&c| c == card).count();
        L::Slot::pool()
            .filter(|&slot| {
                let object = self.object(slot);
                self.is_emblem(slot) && object.owner() == Some(player) && object.card == card
            })
            .nth(earlier)
            .map(|slot| self.object_ref(slot))
    }

    /// The slots of the emblems of every player, empty without a scan while nobody has one.
    pub(crate) fn emblem_slots(&self) -> Bitboard<L::Slot> {
        let mut players = self.players.as_slice().iter();
        if players.all(|player| player.emblems.is_empty()) {
            return Bitboard::EMPTY;
        }
        L::Slot::pool()
            .filter(|&slot| self.is_emblem(slot))
            .collect()
    }

    /// Whether the object in `slot` is an emblem: an object of the command zone in no deck's
    /// slot, since a commander there keeps its deck slot. No card and no token.
    #[inline]
    pub fn is_emblem(&self, slot: L::Slot) -> bool {
        let object = self.object(slot);
        object.zone() == Zone::Command
            && !matches!(slot.place(), SlotPlace::Deck(..))
            && (object.owner())
                .is_some_and(|player| self.player(player).emblems().contains(&object.card))
    }

    /// The emblems of a player who leaves the game leave it with them (see [CR 800.4a]): "all
    /// objects (see rule 109) owned by that player leave the game".
    ///
    /// # Errors
    ///
    /// As [`State::move_object`].
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    pub fn remove_emblems(&mut self, player: Seat) -> Result<(), Full> {
        while let Some(at) = self.player(player).emblems().len().checked_sub(1) {
            if let Some(object) = self.emblem_object(player, at) {
                self.move_object(&mut Sink::off(), object.slot, Zone::Nowhere, Place::Top)?;
            }
            self.player_mut(player).emblems.pop();
            self.flags.derived_dirty = true;
        }
        Ok(())
    }
}

//! What the graveyards of some players hold, counted for an amount or a filter: how many cards,
//! their card types and their greatest mana value.
//!
//! Implements: none. Counts cards for the amounts that read graveyards.

use vellum_card::{Filter, Types, Words, Zone};

use crate::ids::Seat;
use crate::layout::Layout;
use crate::object::Flag;
use crate::player_set::PlayerSet;
use crate::state::{State, ZoneKey};
use crate::static_ability::GraveyardScope;
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// The players whose graveyards `scope` names for `you`, the controller of the ability or
    /// the owner of its card off the battlefield. Nobody's without one, and a shared graveyard,
    /// which is every player's, once.
    pub(in crate::query) fn graveyard_owners(
        &self,
        scope: GraveyardScope,
        you: Option<Seat>,
    ) -> PlayerSet {
        match scope {
            GraveyardScope::All => self.zone_owners(Zone::Graveyard),
            GraveyardScope::Controller => you.map_or(PlayerSet::NOBODY, PlayerSet::only),
            GraveyardScope::Opponents => you.map_or(PlayerSet::NOBODY, |u| self.opponents_of(u)),
            GraveyardScope::AttachedController => PlayerSet::NOBODY,
        }
    }

    /// Counts cards in the named graveyards, counting a shared graveyard once.
    /// The ordered piles give the count by length. Only objects in the shared slot pool
    /// can be temporary noncards (see [CR 111.6]: "A token isn't a card").
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn cards_in_graveyard_scope(&self, scope: GraveyardScope, you: Option<Seat>) -> usize {
        let piles = self.graveyard_owners(scope, you);
        let len: usize = piles
            .in_seat_order()
            .map(|seat| self.graveyard(seat).len())
            .sum();
        if len == 0 {
            return 0;
        }
        let noncards: usize = piles
            .in_seat_order()
            .map(|seat| {
                let pool = self.zone(ZoneKey::Of(seat, Zone::Graveyard)) & L::TOKEN_POOL;
                pool.iter()
                    .filter(|&slot| {
                        let object = self.object(slot);
                        object.is_token() || object.flags().has(Flag::Copy)
                    })
                    .count()
            })
            .sum();
        len - noncards
    }

    /// The number of distinct card types across all graveyards.
    pub fn card_types_in_graveyards(&self, t: &GameTable) -> usize {
        self.card_types_in_graveyard_scope(t, GraveyardScope::All, None)
    }

    /// The cards in the named graveyards that pass `filter`, one built only from what is printed
    /// on a card ([`crate::static_ability::reads_printed`]), its subtype words
    /// read through `words`. See [CR 111.6]: "A token isn't a card". Like the distinct-type
    /// count, this uses the cards' own type lines and abilities while the layers are being
    /// recomputed.
    ///
    /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
    #[cold]
    #[inline(never)]
    pub fn graveyard_cards_passing(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
        filter: Filter,
        words: &Words,
    ) -> usize {
        if matches!(filter, Filter::Any) {
            return self.cards_in_graveyard_scope(scope, you);
        }
        let piles = self.graveyard_owners(scope, you);
        piles
            .in_seat_order()
            .map(|seat| {
                let cards = self.graveyard(seat).iter().filter(|&&slot| {
                    let object = self.object(slot);
                    !object.is_token()
                        && !object.flags().has(Flag::Copy)
                        && self.passes_printed(t, slot, filter, words)
                });
                cards.count()
            })
            .sum()
    }

    /// The greatest mana value among the cards in the graveyards `scope` names that pass
    /// `filter`, and 0 with none, as "the greatest mana value among cards in your graveyard"
    /// reads it. Which cards count is as [`State::graveyard_cards_passing`] says.
    #[cold]
    #[inline(never)]
    pub fn greatest_graveyard_mana_value(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
        filter: Filter,
        words: &Words,
    ) -> usize {
        let greatest = self
            .graveyard_owners(scope, you)
            .in_seat_order()
            .flat_map(|seat| self.graveyard(seat).iter().copied())
            .filter(|&slot| {
                let object = self.object(slot);
                !object.is_token()
                    && !object.flags().has(Flag::Copy)
                    && (matches!(filter, Filter::Any)
                        || self.passes_printed(t, slot, filter, words))
            })
            .map(|slot| self.mana_value(t, slot))
            .max();
        usize::try_from(greatest.unwrap_or(0)).unwrap_or(usize::MAX)
    }

    /// Whether the card in `slot`, in a graveyard, passes `filter`, one that asks only for
    /// what is printed on a card ([`crate::static_ability::reads_printed`]).
    pub(in crate::query) fn passes_printed(
        &self,
        t: &GameTable,
        slot: L::Slot,
        filter: Filter,
        words: &Words,
    ) -> bool {
        if let Filter::Types(types) = filter {
            self.types_without_reach(t, slot).intersects(types)
        } else if let Filter::Supertypes(supertypes) = filter {
            self.copiable(slot).supertypes(t).intersects(supertypes)
        } else if let Filter::SubtypeWord(word) = filter {
            self.has_subtype_without_reach(t, slot, word.read(words))
        } else if let Filter::Named(name) = filter {
            self.has_name(t, slot, name)
        } else if matches!(filter, Filter::HasAdventure) {
            self.has_adventure(t, slot)
        } else if matches!(filter, Filter::HasCycling) {
            crate::filter::has_own_cycling(self, t, slot)
        } else if matches!(filter, Filter::HasFlashback) {
            crate::filter::printed_flashback(self, t, slot)
        } else if matches!(filter, Filter::DoubleFaced) {
            self.is_double_faced(t, slot)
        } else if matches!(filter, Filter::Historic) {
            (Filter::HISTORIC_PARTS.iter()).any(|&part| self.passes_printed(t, slot, part, words))
        } else if let Filter::Not(filter) = filter {
            !self.passes_printed(t, slot, *filter, words)
        } else if let Filter::All(filters) = filter {
            (filters.iter()).all(|&filter| self.passes_printed(t, slot, filter, words))
        } else if let Filter::AnyOf(filters) = filter {
            (filters.iter()).any(|&filter| self.passes_printed(t, slot, filter, words))
        } else {
            debug_assert!(
                matches!(filter, Filter::Any),
                "the card table refuses a graveyard filter of anything but a type line"
            );
            true
        }
    }

    /// The number of card types among the cards in the named graveyards (see [CR 300.1]): "The card
    /// types are artifact, battle, conspiracy, creature, dungeon, enchantment, instant,
    /// kindred, land, phenomenon, plane, planeswalker, scheme, sorcery, and vanguard." Each type
    /// counts once, however many cards have it. A token in a graveyard is not a card
    /// (see [CR 108.2]) and counts for nothing in the moment before it ceases to exist
    /// (see [CR 111.7]): "A token that's in a zone other than the battlefield ceases to exist." The
    /// graveyards are read in seat order, a shared graveyard once. The layers pass the
    /// ability's controller as they apply (see [CR 109.5]): "For a static ability, this is
    /// the current controller of the object it's on."
    ///
    /// A split card has the card types of both halves there (see [CR 709.4c]): "A split card
    /// has each card type specified on either of its halves". The effects that change the
    /// characteristics of cards in other zones are not read here: their filters may read a
    /// graveyard card's power, which a characteristic-defining ability of this kind defines
    /// by this count.
    ///
    /// [CR 300.1]: https://yawgatog.com/resources/magic-rules/#R3001
    /// [CR 108.2]: https://yawgatog.com/resources/magic-rules/#R1082
    /// [CR 111.7]: https://yawgatog.com/resources/magic-rules/#R1117
    /// [CR 709.4c]: https://yawgatog.com/resources/magic-rules/#R7094c
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    #[cold]
    #[inline(never)]
    pub fn card_types_in_graveyard_scope(
        &self,
        t: &GameTable,
        scope: GraveyardScope,
        you: Option<Seat>,
    ) -> usize {
        let owners = self.graveyard_owners(scope, you);
        usize::try_from(self.graveyard_card_types(t, owners).0.count_ones())
            .expect("a bit count fits in usize")
    }

    /// The card types counted by [`Self::card_types_in_graveyard_scope`], also used by the
    /// inspector to list the distinct types behind a count.
    pub fn graveyard_card_types(&self, t: &GameTable, owners: PlayerSet) -> Types {
        let mut types = Types::NONE;
        for player in owners.in_seat_order() {
            for &slot in self.graveyard(player) {
                if self.object(slot).is_token() {
                    continue;
                }
                types = types.union(if t.can(Capability::OtherZoneCharacteristics) {
                    self.types_without_reach(t, slot)
                } else {
                    self.definition(slot).face(t).types
                });
            }
        }
        types
    }
}

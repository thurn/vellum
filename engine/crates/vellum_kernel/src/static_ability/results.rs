//! What the layers have made of the permanents so far, as a static ability's "as long as"
//! reads it.
//!
//! Implements: none. The interface the rules implement over their layer results.

use crate::query::ExiledCards;
use vellum_card::Filter;

use super::{GraveyardScope, NamedPlayer};
use crate::ids::Seat;

/// What the layers have made of the permanents so far, for a condition that reads it
/// ([`reads_results`](super::reads_results)): the rules implement it over the results of the layers before the
/// one the condition's effect applies in.
pub trait LayerResults {
    /// Whether the permanent with the ability passes `filter`.
    fn is(&self, filter: Filter) -> bool;

    /// Whether the permanent with the ability is attached to a permanent that passes `filter`,
    /// read for the controller of the one with the ability: "as long as The Aetherspark is
    /// attached to a creature". Only the layers' own results, which know the attachments, read
    /// it.
    fn host_is(&self, _filter: Filter) -> bool {
        unreachable!("what a permanent is attached to is read as the layer applies")
    }

    /// Whether any permanent passes `filter` for the controller of the permanent with the ability.
    fn any(&self, filter: Filter) -> bool {
        self.count(filter) != 0
    }

    /// The number of permanents that pass `filter`, read for the controller of the
    /// permanent with the ability.
    fn count(&self, filter: Filter) -> usize;

    /// The number of permanents that pass `filter`, as [`LayerResults::count`] reads them, but
    /// the permanent with the ability.
    fn count_others(&self, filter: Filter) -> usize {
        self.count(filter) - usize::from(self.is(filter))
    }

    /// The number of permanents that pass `filter`, read as [`LayerResults::count`] reads it, that
    /// the player `whose` names controls, or none while it names nobody: the permanent with the
    /// ability is attached to nothing, or chose no player or one who has left the game. Only the
    /// layers' own results, which know the attachments, read it.
    fn count_controlled_by(&self, _whose: NamedPlayer, _filter: Filter) -> usize {
        unreachable!("a named player's permanents are counted as the layer applies")
    }

    /// The greatest number of permanents that pass `filter` for any one opponent of the controller
    /// of the permanent with the ability, who is the filter's "you" ([`vellum_card::Amount::Most`]
    /// over opponents). Only the layers' own results, which know the opponents, read it.
    fn most_opposing_count(&self, _filter: Filter) -> usize {
        unreachable!("opponents' permanents are counted as the layer applies")
    }

    /// Whether the color that the permanent with the ability chose is more common than any other
    /// among the nontoken permanents of the player it chose
    /// ([`vellum_card::Condition::ChosenColorMostCommon`]). Only the layers' own results, which have
    /// every permanent's colors and controller so far, read it.
    fn chosen_color_most_common(&self) -> bool {
        unreachable!("the permanents' colors are counted as the layer applies")
    }

    /// The colors that no other color is more common than among all permanents
    /// ([`vellum_card::Condition::MostCommonColor`]). Only the layers' own results, which have
    /// every permanent's colors so far, read it.
    fn most_common_colors(&self) -> vellum_card::Colors {
        unreachable!("the permanents' colors are counted as the layer applies")
    }

    /// The number of cards in the hand of the controller of the permanent with the ability.
    fn own_hand(&self) -> u32;

    /// The controller of the permanent with the ability as the layers so far left it: after
    /// layer 2, the player who controls it (see [CR 109.5]): "For a static ability, this is
    /// the current controller of the object it's on."
    ///
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    fn you(&self) -> Seat;

    /// Whether that player's library has a top card and it passes `filter`. Only the layers' own
    /// results, which have the game's table, read it.
    fn library_top_is(&self, _filter: Filter) -> bool {
        unreachable!("the top card of a library is read as the layer applies")
    }

    /// The starting life total of `player` in this game's format. Only the layers' own results,
    /// which have the game's table, read it.
    fn starting_life(&self, _player: Seat) -> i64 {
        unreachable!("a starting life total is read as the layer applies")
    }

    /// The cards in the named graveyard that pass the filter.
    fn graveyard_cards(&self, _: GraveyardScope, filter: Filter) -> usize;

    /// The greatest number of cards in any opponent's graveyard that pass the filter
    /// ([`vellum_card::Amount::Most`] over opponents' graveyards). Only the layers' own
    /// results, which have the game's table, read it.
    fn most_opposing_graveyard_cards(&self, _filter: Filter) -> usize {
        unreachable!("opponents' graveyard cards are counted as the layer applies")
    }

    /// The number of cards in exile that `owners` own, the controller of this permanent or that
    /// player's opponents, and that have `quality` ([`exiled_owned`](super::exiled_owned)).
    fn exiled_cards(&self, owners: vellum_card::Players, quality: Filter) -> usize;

    /// The number of distinct card types in the named graveyards.
    fn graveyard_types(&self, scope: GraveyardScope) -> usize;

    /// The number of different mana values among the cards in the named graveyards. Only the
    /// layers' own results, which have the game's table, read it.
    fn graveyard_mana_values(&self, _scope: GraveyardScope) -> usize {
        unreachable!("mana values in graveyards are counted as the layer applies")
    }

    /// The number of card types among the cards exiled with the permanent with the ability
    /// (see [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)).
    fn exiled_card_types(&self) -> u32;

    /// The number of those cards exiled with the permanent with the ability
    /// (see [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)).
    fn exiled_with_count(&self, cards: ExiledCards) -> u32;

    /// The number of different powers among the permanents that pass `filter`, read for the
    /// controller of the permanent with the ability ([`vellum_card::Amount::Distinct`] of powers).
    /// Only a condition read after every layer has applied asks it.
    fn different_powers(&self, filter: Filter) -> usize;

    /// The number of different kinds of counters among the permanents that pass `filter`, read
    /// for the controller of the permanent with the ability ([`vellum_card::Amount::Distinct`] of
    /// kinds of counters).
    fn counter_kinds(&self, filter: Filter) -> usize;

    /// The total number of counters of `kind` among the permanents that pass `filter`, read
    /// for the controller of the permanent with the ability ([`vellum_card::Amount::Counters`]).
    fn counters_on(&self, filter: Filter, kind: vellum_card::CounterKind) -> usize;

    /// The total number of counters of every kind among the permanents that pass `filter`, read
    /// for the controller of the permanent with the ability ([`vellum_card::Amount::AllCounters`]).
    /// Only the layers' own results read it.
    fn counters_among(&self, _filter: Filter) -> usize {
        unreachable!("counters are read as the layer applies")
    }

    /// The number of unlocked doors among the permanents that pass `filter`, as
    /// [`LayerResults::count`] reads them ([`vellum_card::Amount::UnlockedDoors`]).
    fn unlocked_doors(&self, filter: Filter) -> usize;

    /// The devotion to `colors` of the controller of the permanent with the ability (see
    /// CR 700.5): the mana symbols of those colors in the mana costs of the permanents they
    /// control after layer 2, read from those costs after copy effects, layer 1 (see
    /// CR 700.5a: "A player's devotion to each color and combination of colors ... is
    /// calculated after considering any copy, control, or text-changing effects but before any
    /// other effects that modify the characteristics of permanents.").
    fn devotion(&self, colors: vellum_card::Colors) -> u32;

    /// `tally` of this turn summed over `players` (you, each opponent or each player), of
    /// the controller of the permanent with the ability ([`vellum_card::Amount::Tally`]). Only
    /// the layers' own results, which have the game's table, read it.
    fn tally(&self, _players: vellum_card::Players, _tally: vellum_card::Tally) -> i64 {
        unreachable!("a tally is read as the layer applies")
    }

    /// Whether `tally` happened this turn for any of `players`, as [`LayerResults::tally`]
    /// reads them.
    fn tally_happened(&self, _players: vellum_card::Players, _tally: vellum_card::Tally) -> bool {
        unreachable!("a tally is read as the layer applies")
    }

    /// Whether any of `players` (you or each opponent) cast a spell this turn that `filter`
    /// accepted ([`vellum_card::Condition::CastSpellThisTurn`]), as [`LayerResults::tally`] reads
    /// them.
    fn cast_spell_kind(&self, _players: vellum_card::Players, _filter: &Filter) -> bool {
        unreachable!("what was cast this turn is read as the layer applies")
    }

    /// Whether any of `players` (you or each opponent) attacked this turn with `least` different
    /// creatures that `filter` accepted ([`vellum_card::Condition::AttackedWithAtLeast`]), as
    /// [`LayerResults::tally`] reads them.
    fn attacked_with_at_least(
        &self,
        _players: vellum_card::Players,
        _filter: &'static Filter,
        _least: u8,
    ) -> bool {
        unreachable!("what attacked this turn is read as the layer applies")
    }

    /// Whether any of `players` (you or each opponent) put a counter this turn on a permanent that
    /// `filter` accepted ([`vellum_card::Condition::PutCounterOnThisTurn`]), as
    /// [`LayerResults::tally`] reads them.
    fn put_counter_on_kind(&self, _players: vellum_card::Players, _filter: &Filter) -> bool {
        unreachable!("the counters put this turn are read as the layer applies")
    }

    /// Whether a permanent that `filter` accepted entered under one of `players`' control
    /// this turn, with `another` one that is not the ability's source
    /// ([`vellum_card::Condition::EnteredThisTurnUnder`]). Only the layers' own results,
    /// which have the game's table, read it.
    fn entered_under(
        &self,
        _players: vellum_card::Players,
        _filter: &Filter,
        _another: bool,
    ) -> bool {
        unreachable!("what entered this turn is read as the layer applies")
    }
}

/// No layer results, for a condition that reads none: what a caller passes [`holds`](super::holds) for a
/// condition [`reads_results`](super::reads_results) says no to.
pub struct NoResults;

impl LayerResults for NoResults {
    fn is(&self, _: Filter) -> bool {
        unreachable!("a condition that reads the layer results is read as they apply")
    }

    fn own_hand(&self) -> u32 {
        unreachable!("the controller is known when the layer applies")
    }

    fn you(&self) -> Seat {
        unreachable!("the controller is known when the layer applies")
    }

    fn graveyard_cards(&self, _: GraveyardScope, _: Filter) -> usize {
        unreachable!("graveyard cards are counted as the layer applies")
    }

    fn exiled_cards(&self, _: vellum_card::Players, _: Filter) -> usize {
        unreachable!("exiled cards are counted as the layer applies")
    }

    fn graveyard_types(&self, _: GraveyardScope) -> usize {
        unreachable!("graveyard types are counted as the layer applies")
    }

    fn exiled_card_types(&self) -> u32 {
        unreachable!("exiled cards are counted as the layer applies")
    }

    fn exiled_with_count(&self, _: ExiledCards) -> u32 {
        unreachable!("exiled cards are counted as the layer applies")
    }

    fn different_powers(&self, _: Filter) -> usize {
        unreachable!("powers are read after the layers apply")
    }

    fn counter_kinds(&self, _: Filter) -> usize {
        unreachable!("counters are read as the layer applies")
    }

    fn counters_on(&self, _: Filter, _: vellum_card::CounterKind) -> usize {
        unreachable!("counters are read as the layer applies")
    }

    fn unlocked_doors(&self, _: Filter) -> usize {
        unreachable!("doors are counted as the layer applies")
    }

    fn devotion(&self, _: vellum_card::Colors) -> u32 {
        unreachable!("devotion is counted as the layer applies")
    }

    fn count(&self, _: Filter) -> usize {
        unreachable!("a condition that reads the layer results is read as they apply")
    }
}

/// What a condition of a card off the battlefield is read with: who "you" is, the card's
/// owner. The card check refuses such a condition that reads anything but players' counters
/// ([`vellum_card::Face::flashback_only_if`]), so nothing else is asked.
pub(crate) struct CardOwner(pub(crate) Seat);

impl LayerResults for CardOwner {
    fn is(&self, _: Filter) -> bool {
        unreachable!("a card's own condition reads only counters")
    }

    fn own_hand(&self) -> u32 {
        unreachable!("a card's own condition reads only counters")
    }

    fn you(&self) -> Seat {
        self.0
    }

    fn graveyard_cards(&self, _: GraveyardScope, _: Filter) -> usize {
        unreachable!("a card's own condition reads only counters")
    }

    fn exiled_cards(&self, _: vellum_card::Players, _: Filter) -> usize {
        unreachable!("a card's own condition reads only counters")
    }

    fn graveyard_types(&self, _: GraveyardScope) -> usize {
        unreachable!("a card's own condition reads only counters")
    }

    fn exiled_card_types(&self) -> u32 {
        unreachable!("a card's own condition reads only counters")
    }

    fn exiled_with_count(&self, _: ExiledCards) -> u32 {
        unreachable!("a card's own condition reads only counters")
    }

    fn different_powers(&self, _: Filter) -> usize {
        unreachable!("a card's own condition reads only counters")
    }

    fn counter_kinds(&self, _: Filter) -> usize {
        unreachable!("a card's own condition reads only counters")
    }

    fn counters_on(&self, _: Filter, _: vellum_card::CounterKind) -> usize {
        unreachable!("a card's own condition reads only counters")
    }

    fn unlocked_doors(&self, _: Filter) -> usize {
        unreachable!("a card's own condition reads only counters")
    }

    fn devotion(&self, _: vellum_card::Colors) -> u32 {
        unreachable!("a card's own condition reads only counters")
    }

    fn count(&self, _: Filter) -> usize {
        unreachable!("a card's own condition reads only counters")
    }
}

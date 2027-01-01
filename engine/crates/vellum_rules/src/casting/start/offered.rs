//! The terms of a spell cast while an effect resolves, started on the spell.
//!
//! Implements: none. The parent module declares casting during a resolution.

use vellum_card::{CastFace, CastTerms, FaceIx};
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::steps;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::state::{Continuous, CostChange, Duration, Pending, SpendAs, State};
use crate::table::GameTable;
use crate::zones::tokens::answered;

use super::kind::Limit;
use super::{begin_stated, offer_spell};

/// The terms a spell cast while an effect resolves is cast on, and the card of that effect.
/// The definition check holds them to those an offer can say: without paying the mana cost,
/// paying generic mana or counters for its mana value instead, mana of any type, and exile or the
/// bottom of a library instead of a graveyard.
#[derive(Clone, Copy)]
pub(crate) struct Offered<L: Layout> {
    pub(in crate::casting) terms: CastTerms,
    pub(in crate::casting) source: L::Card,
    pub(super) limit: Limit,
}

impl<L: Layout> Offered<L> {
    /// Whether this immediate offer waives the spell's mana cost (free, counters, or life).
    pub(in crate::casting) const fn waives_mana_cost(&self) -> bool {
        self.terms.free
            || self.terms.counters_for_mana_value.is_some()
            || self.terms.pay_life_mana_value
    }

    /// Starts the terms on `spell`, just put on the stack. "If that spell would be put into your
    /// graveyard, exile it instead", or put it on the bottom of a library, is about the spell
    /// wherever it leaves the stack from, so it covers one that is countered too (see CR 614.1a).
    pub(in crate::casting) fn begin_on_spell(
        &self,
        s: &mut State<L>,
        t: &GameTable,
        spell: Spell<L>,
        face: FaceIx,
    ) -> Result<(), Full> {
        // "By paying {1} rather than paying its mana cost", which adds to the total as an increase
        // does (see CR 601.2f), as a permission's does ([`super::begin_on_spell`]).
        if let Some(cost) = self.terms.instead {
            let cost = Continuous::Cost(spell, CostChange::Increase(cost.generic));
            s.start_effect(self.source, cost, Duration::Indefinite)?;
        }
        let mut terms = self.terms;
        // "If an instant or sorcery spell cast this way ...": of the face cast.
        if let Some(kind) = terms.exiled_if {
            terms.exiled_instead = super::kind::casts_kind(s, t, spell.slot(), face, *kind);
        }
        let replacement = crate::casting::terms::replacement(&terms);
        self.limit.begin_on_spell(s, t, spell, face, self.source)?;
        begin_stated(s, spell, self.source, SpendAs::of(self.terms), replacement)
    }
}

/// Offers `player` to play `card` without paying its mana cost, a land as a land play and anything
/// else as a spell ([`CastFace::Played`]), while an effect resolves (see CR 608.2g).
///
/// # Errors
///
/// Returns [`Stop::Pause`] for an unanswered choice and [`Stop::Full`] at a capacity limit.
pub(crate) fn offer_play_free<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    card: L::Slot,
    player: Seat,
) -> Result<(), Stop> {
    let cards = Bitboard::single(card);
    let (terms, face) = (CastTerms::FREE, CastFace::Played);
    offer_spell(
        game, resolution, cards, player, terms, None, false, face, None, 0,
    )
    .map(|_| ())
}

/// Takes a cast from its announcement to its payment, each answer from the resolution's source.
pub(super) fn answer_steps<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    option: Opt<L>,
    terms: CastTerms,
    limit: Limit,
) -> Result<(), Stop> {
    let offered = Offered {
        terms,
        source: resolution.entry.card(),
        limit,
    };
    steps::begin_cast(
        game.state,
        game.table,
        game.sink,
        player,
        option,
        Some(&offered),
        None,
    )?;
    while let Pending::Casting(casting) = *game.state.pending() {
        let question = steps::decision(game.state, game.table, game.sink, &casting)?;
        let choice = resolution.answer_cast_step(game, &question)?;
        let parted = answered::in_decision(game.state, game.sink, &question, choice)?;
        let (question, choice) = parted.unwrap_or((question, choice));
        steps::perform(
            game.state,
            game.table,
            game.sink,
            casting,
            question.candidates.option(choice),
            question.candidates.object(choice),
        )?;
    }
    Ok(())
}

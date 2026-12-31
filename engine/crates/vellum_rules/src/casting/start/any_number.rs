//! The offer to cast any number of cards, or of copies of them, one after another as an effect
//! resolves.
//!
//! Implements: none. The parent module declares casting during a resolution.

use vellum_card::{CastFace, CastTerms, Filter};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::resolution::Resolution;

use vellum_card::{CastBudget, Stat};

use vellum_kernel::Number as _;

use super::{cast_during_resolution, kind, offer_options, offer_spell};
use crate::card::{Prompt, Purpose};
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::layout::Queue;

/// "You may cast any number of spells from among them": offers `player` one of `cards` after
/// another, until they decline or none left can be cast. Each spell is put on the stack and paid
/// for before the next is offered (see CR 608.2g), so one card may be cast because of another. A
/// card whose cast is over is offered no more, wherever it is. With `copy`, "Copy them. You may
/// cast any number of the copies": each spell is a copy of its card, made as it is chosen, and one
/// copy of each is offered. With [`CastFace::Played`], "you may play lands and cast spells from
/// among them": a land is offered while its player has a land play left on their own turn. With
/// `most`, "up to": no offer follows that many casts, and with a total mana value each offer
/// is of the spells that still fit beside those cast. The slots of the spells cast and the lands
/// played. With [`CastBudget::again`] a card cast stays on offer.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn offer_any_number<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    mut cards: Bitboard<L::Slot>,
    player: Seat,
    terms: CastTerms,
    below: Option<i64>,
    copy: bool,
    face: CastFace,
    shared: u64,
    most: Option<CastBudget>,
) -> Result<Bitboard<L::Slot>, Stop> {
    if most.is_some_and(|most| most.if_able) {
        return cast_each_if_able(game, resolution, cards, player, terms, copy);
    }
    let mut cast = Bitboard::EMPTY;
    let mut left = most.and_then(|most| {
        if most.within_x {
            Some(resolution.entry.x.to_i64())
        } else {
            most.total_mana_value.map(i64::from)
        }
    });
    while most.is_none_or(|most| game.state.unstacked(cast).count() < u32::from(most.spells)) {
        // A spell fits if its mana value is below one more than what is left of the total.
        let fits = left.map(|left| left.saturating_add(1));
        let below = fits.map_or(below, |fits| Some(below.map_or(fits, |b| b.min(fits))));
        let Some(spell) = offer_spell(
            game, resolution, cards, player, terms, below, copy, face, None, shared,
        )?
        else {
            break;
        };
        if let Some(left) = &mut left {
            let spent = game
                .state
                .filter_stat(game.table, spell.slot, Stat::ManaValue);
            *left = left.saturating_sub(spent);
        }
        cast.insert(spell.slot);
        if most.is_none_or(|most| !most.again) {
            cards.remove(spell.card);
        }
    }
    Ok(cast)
}

/// "Cast any number of `kind` spells from among `cards` without paying their mana costs"
/// ([`offer_any_number`]). What is asked is the spell each way of casting a card would make (see
/// CR 601.3e). The slots of the spells cast.
#[cold]
#[inline(never)]
pub(crate) fn cast_any_number_of_kind_free<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Bitboard<L::Slot>,
    player: Seat,
    kind: &'static Filter,
) -> Result<Bitboard<L::Slot>, Stop> {
    let terms = CastTerms {
        spell: Some(kind),
        ..CastTerms::FREE
    };
    let shared = kind::compared_with(run, kind)?;
    let (game, resolution) = run.resolving();
    let up = CastFace::Up;
    offer_any_number(
        game, resolution, cards, player, terms, None, false, up, shared, None,
    )
}

/// "Cast the copies if able": casts one of `cards` after another with no way to decline, until
/// none left can be cast, and the slots of the spells cast. A lone way to cast is taken without
/// asking. See [CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g): "If an effect
/// specifically instructs or allows a player to cast a spell during resolution, they do so by
/// following the steps in rules 601.2a-i, except no player receives priority after it's cast."
#[cold]
#[inline(never)]
fn cast_each_if_able<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    mut cards: Bitboard<L::Slot>,
    player: Seat,
    terms: CastTerms,
    copy: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut cast = Bitboard::EMPTY;
    while !cards.is_empty() {
        // The spell before may have changed what a rule allows (see CR 601.3).
        layers::refresh(game.state, game.table, game.sink)?;
        let mut options = offer_options(game.state, game.table, cards, player, terms, None)?;
        options.retain(|&option| !matches!(option, Opt::Pass));
        if options.is_empty() {
            break;
        }
        let prompt = Prompt::new(Purpose::CastOffer);
        let question =
            Decision::options(player, DecisionKind::CastOffer, options, prompt).about(cards);
        let choice = resolution.answer_cast_step(game, &question)?;
        let Some(Opt::Cast { slot, how }) = question.candidates.option(choice) else {
            break;
        };
        let (face, costs) = how.parts();
        // See CR 707.12: the copy "is created in the same zone the object is in and then cast".
        let spell = if copy {
            game.state
                .make_card_copy(game.table, game.sink, slot, player)?
        } else {
            slot
        };
        let option = Opt::cast(spell, face, costs);
        if cast_during_resolution(game, resolution, player, option, terms)? {
            cast.insert(spell);
        }
        cards.remove(slot);
    }
    Ok(cast)
}

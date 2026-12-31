//! [`vellum_card::ChoiceEffect::RevealUntilMatches`]: reveal cards from the top of your library
//! until X matching cards are revealed (or the library is exhausted), keeping every revealed card
//! as one set, then take all matches, any number of matches, or up to one card of each color
//! among the named objects.
//!
//! Implements: none. Delegates reveal, shuffle, and layer refresh to existing modules.

use vellum_card::{Amount, Colors, Filter, Prompt, Purpose, PutTo, RevealSelection, prompt};

use crate::actions::reveal::reveal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones::{self, library};

/// Reveals cards from the top of the controller's library until `count` matching cards are
/// revealed or the library runs out (see [CR 609.3]). Both `count` and, for
/// [`RevealSelection::OnePerColor`], the set of colors among the named objects are determined once
/// before anything is revealed (see [CR 608.2h]: "If an effect requires information from the game
/// ... the answer is determined only once, when the effect is applied.").
///
/// Out of line: only a game with a card using `RevealUntilMatches` comes here.
///
/// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
/// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
/// [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    count: &'static Amount,
    filter: &'static Filter,
    take: RevealSelection,
    shuffle_rest: bool,
) -> Result<Outcome<L>, Stop> {
    {
        let (game, _) = run.resolving();
        layers::refresh(game.state, game.table, game.sink)?;
    }
    let wanted = run.scene().count_amount(*count)?;
    // Determine the eligible color set before revealing any cards (see CR 608.2h).
    let color_pool = match take {
        RevealSelection::OnePerColor(objects) => run.scene().colors_of(*objects),
        RevealSelection::AllMatches | RevealSelection::AnyMatches => Colors::NONE,
    };

    let you = run.you();
    let mut shown = Bitboard::EMPTY;
    let mut matched = Bitboard::EMPTY;
    let mut left = wanted;

    // Read the library anew for each card: revealing a card may fix which card it is.
    // Every revealed card stays in `shown` so `OnePerColor` can choose from the entire set
    // (including revealed colored lands even when the reveal filter rejects lands).
    while left > 0 {
        let next = {
            let (game, _) = run.resolving();
            (game.state.library_cards_from_top(you)).find(|&slot| !shown.contains(slot))
        };
        let Some(slot) = next else { break };
        {
            let (game, _) = run.resolving();
            reveal(game, you, slot);
        }
        shown.insert(slot);
        if !run
            .scene()
            .passing(Bitboard::single(slot), *filter)
            .is_empty()
        {
            matched.insert(slot);
            left -= 1;
        }
    }

    let moved = match take {
        RevealSelection::AllMatches => {
            let (game, _) = run.resolving();
            library::put_to(game, you, matched, PutTo::Battlefield { tapped: false })?;
            matched & game.state.in_zone(Zone::Battlefield)
        }
        RevealSelection::AnyMatches => {
            let chosen = if matched.is_empty() {
                Bitboard::EMPTY
            } else {
                let total =
                    u16::try_from(run.state().unstacked(matched).count()).unwrap_or(u16::MAX);
                let max = run.state().unstacked(matched).count();
                let prompt = Prompt::new(Purpose::Look)
                    .count(total)
                    .most(total)
                    .places(prompt::Place::Battlefield, prompt::Place::Bottom);
                let (game, resolution) = run.resolving();
                choices::pick_up_to(game, resolution, you, matched, 0, max, prompt)?
            };
            let (game, _) = run.resolving();
            library::put_to(game, you, chosen, PutTo::Battlefield { tapped: false })?;
            chosen & game.state.in_zone(Zone::Battlefield)
        }
        RevealSelection::OnePerColor(_) => {
            // Walk the five colors in WUBRG order (see CR 105.2). Each chosen card is removed
            // from later offers so a multicolor card is eligible for either color but never
            // chosen twice.
            let mut taken = Bitboard::EMPTY;
            let total = u16::try_from(run.state().unstacked(shown).count()).unwrap_or(u16::MAX);
            for color in Colors::EACH {
                if !color_pool.intersects(color) {
                    continue;
                }
                let eligible = {
                    let (game, _) = run.resolving();
                    (shown & !taken)
                        .filter(|slot| game.state.colors(game.table, slot).intersects(color))
                };
                if eligible.is_empty() {
                    continue;
                }
                let prompt = Prompt::new(Purpose::Look)
                    .count(total)
                    .most(1)
                    .places(prompt::Place::Exile, prompt::Place::None);
                let (game, resolution) = run.resolving();
                if let Some(slot) = choices::pick_or_end(game, resolution, you, eligible, prompt)? {
                    taken.insert(slot);
                }
            }
            let (game, _) = run.resolving();
            zones::move_all_by(game, you, taken, Zone::Exile, Reason::Effect)?;
            taken & game.state.in_zone(Zone::Exile)
        }
    };

    let (game, _) = run.resolving();
    if shuffle_rest {
        crate::actions::shuffle::shuffle(game, you)?;
    } else {
        let rest = shown & game.state.in_zone(Zone::Library);
        if !rest.is_empty() {
            library::put_on_bottom_in_random_order(game, you, rest)?;
        }
    }

    Ok(Outcome::acted_on(game.state, moved))
}

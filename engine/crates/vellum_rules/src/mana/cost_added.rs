//! Adding the mana that the symbols of a mana cost represent
//! ([`vellum_card::ChoiceEffect::AddManaCostOf`]).
//!
//! Implements: CR 106.8, CR 106.9, CR 106.10, CR 106.11

use vellum_card::{ChosenKind, ManaCost, Objects, Players, Prompt};
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;

use super::add::add_by;
use crate::bitboard::Bitboard;
use crate::card::{ManaColor, Purpose, Stop};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// The number of colorless among the values of [`ChosenKind::ColorOrColorless`], after the five
/// colors, which is its place in [`ManaColor::ALL`] too.
const COLORLESS: usize = ManaColor::Colorless.index();

/// "Add mana equal to [permanent]'s mana cost": the ability's controller adds the mana that each
/// symbol of the mana cost of the one permanent `of` names represents, all at once.
///
/// A symbol of one color or of colorless mana adds one such mana, and so does a Phyrexian symbol
/// ([CR 106.9]): "one mana of the color of that symbol is added to that player’s mana pool." A generic
/// symbol adds "that much colorless mana" ([CR 106.10]), and each snow symbol one colorless mana
/// ([CR 106.11]). {X} is 0 on the battlefield (see CR 107.3g). For each hybrid symbol "that player
/// chooses one half of that symbol" ([CR 106.8]): a color, or for a symbol such as {2/W}, "If a generic
/// half is chosen, an amount of colorless mana represented by that half’s number is added", or for
/// one such as {C/W}, one colorless mana. The
/// choices come first, one after another (see CR 608.2d). The outcome is the mana added.
///
/// [CR 106.8]: https://yawgatog.com/resources/magic-rules/#R1068
/// [CR 106.9]: https://yawgatog.com/resources/magic-rules/#R1069
/// [CR 106.10]: https://yawgatog.com/resources/magic-rules/#R10610
/// [CR 106.11]: https://yawgatog.com/resources/magic-rules/#R10611
#[cold]
#[inline(never)]
pub(crate) fn add_mana_cost_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
) -> Result<Outcome<L>, Stop> {
    let ManaCost {
        generic,
        symbols,
        x: _,
        hybrid,
    } = run.scene().mana_cost_of(of);
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let source = run.resolution().entry.object();
    let about = source
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let mut added = symbols.map(u32::from);
    added[COLORLESS] += u32::from(generic) + u32::from(hybrid.snow());
    // The half chosen of one hybrid symbol, whose halves are the bits of `halves`.
    let mut half = |kind: ChosenKind, purpose: Purpose, halves: u8| -> Result<usize, Stop> {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(purpose).count(1).most(1);
        let keep = |number: u16| u16::from(halves) & (1 << number) != 0;
        let chosen = choices::catalog_among(game, resolution, player, kind, prompt, about, keep)?;
        let ChosenValue::Color(color) = chosen else {
            unreachable!("an answer among the halves offered");
        };
        let place = color.0.trailing_zeros() as usize;
        Ok(place.min(COLORLESS))
    };
    for color in 0..COLORLESS {
        for _ in 0..hybrid.colorless_hybrid(color) {
            let halves = (1 << color) | (1 << COLORLESS);
            let chosen = half(
                ChosenKind::ColorOrColorless,
                Purpose::ColorOrColorless,
                halves,
            )?;
            // `symbols` counts it as its color.
            added[color] -= 1;
            added[chosen] += 1;
        }
    }
    for (pair, count) in hybrid.pairs() {
        for _ in 0..count {
            added[half(ChosenKind::Color, Purpose::ManaColor, pair)?] += 1;
        }
    }
    for color in 0..COLORLESS {
        for _ in 0..hybrid.monocolored().count(color) {
            let halves = (1 << color) | (1 << COLORLESS);
            let chosen = half(
                ChosenKind::ColorOrColorless,
                Purpose::ColorOrColorless,
                halves,
            )?;
            added[chosen] += if chosen == COLORLESS { 2 } else { 1 };
        }
    }
    for (kind, &amount) in ManaColor::ALL.into_iter().zip(&added) {
        if amount > 0 {
            let amount = L::Mana::try_from_u64(amount.into()).ok_or(Full::here())?;
            add_by(run, player, source, kind, amount)?;
        }
    }
    Ok(Outcome::of(Bitboard::EMPTY, added.iter().sum())?)
}

//! "The color or colors of your choice" ([`vellum_card::ChoiceEffect::ChooseColors`]).
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{ChosenKind, Colors, Prompt};
use vellum_kernel::chosen::ChosenValue;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{DecisionKind, Opt};
use crate::interpret::{Outcome, Run, catalog, choices};
use crate::layout::Layout;

/// The controller chooses one color, then others one at a time until they stop or have all five
/// (see CR 105.1: "There are five colors in the Magic game: white, blue, black, red, and
/// green."). Colorless is no color, so at least one is chosen. The set is kept as the value the
/// resolution chose, for the modification after this instruction.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let kind = ChosenKind::Color;
    let (game, resolution) = run.resolving();
    let about = Bitboard::EMPTY;
    let first = choices::catalog(game, resolution, you, kind, about)?;
    let ChosenValue::Color(mut colors) = first else {
        unreachable!("a color catalog answers with a color")
    };
    loop {
        let others: Vec<u8> = ChosenValue::<L>::candidates(game.table, kind)
            .filter(|&n| added(catalog::value::<L>(kind, Some(number::<L>(n))), colors).is_some())
            .collect();
        if others.is_empty() {
            break;
        }
        let options = (others.into_iter().map(number::<L>)).chain([Opt::Done]);
        let prompt = Prompt::new(kind.purpose());
        let answer = choices::option(
            game,
            resolution,
            you,
            DecisionKind::ChooseUpTo,
            options,
            prompt,
            about,
        )?;
        if answer == Opt::Done {
            break;
        }
        let value = catalog::value::<L>(kind, Some(answer));
        colors = added(value, colors).expect("an offered color is a new one");
    }
    run.remember_chosen(ChosenValue::Color(colors));
    Ok(Outcome::NOTHING)
}

fn number<L: Layout>(n: u8) -> Opt<L> {
    Opt::Number(L::Count::from(n))
}

/// `colors` with the color of `value`, or `None` where it adds nothing.
fn added<L: Layout>(value: ChosenValue<L>, colors: Colors) -> Option<Colors> {
    let ChosenValue::Color(color) = value else {
        return None;
    };
    (!colors.intersects(color)).then(|| colors.union(color))
}

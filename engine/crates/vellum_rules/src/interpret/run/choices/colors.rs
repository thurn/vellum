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

/// [`vellum_card::ChoiceEffect::ChoosePermanentColorForMana`]: the controller chooses one color
/// from the union of colors among permanents controlled by `players` (no colorless option) and
/// adds one mana of that color (see CR 608.2d). When that union is empty, nothing is produced.
#[cold]
#[inline(never)]
pub(super) fn permanent_color_for_mana<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: vellum_card::Players,
) -> Result<Outcome<L>, Stop> {
    use crate::card::ManaColor;
    use crate::state::Zone;
    use vellum_kernel::Number as _;

    let you = run.you();
    let Some(owner) = run.one(players) else {
        return Ok(Outcome::NOTHING);
    };
    let s = run.state();
    let table = run.scene().t;
    let union = std::cell::Cell::new(Colors::NONE);
    let _ = s.in_zone(Zone::Battlefield).any(|slot| {
        if s.controller(slot) == owner {
            union.set(union.get().union(s.colors(table, slot)));
        }
        false
    });
    let union = union.get();
    if union.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mask = union.0;
    let source = run.resolution().source();
    let about = source
        .filter(|&object| run.state().is_current(object))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let color = if mask.is_power_of_two() {
        ManaColor::ALL[mask.trailing_zeros() as usize]
    } else {
        let prompt = Prompt::new(ChosenKind::Color.purpose());
        let (game, resolution) = run.resolving();
        let chosen = choices::catalog_among(
            game,
            resolution,
            you,
            ChosenKind::Color,
            prompt,
            about,
            |i| mask & (1 << i) != 0,
        )?;
        let ChosenValue::Color(colors) = chosen else {
            unreachable!("a color catalog answers with a color")
        };
        ManaColor::ALL[colors.0.trailing_zeros() as usize]
    };
    let game = run.game();
    let added = crate::mana::recolored(game.state, game.table, you, color);
    crate::mana::add(game, you, source, added, L::Mana::ONE)?;
    run.remember_chosen(ChosenValue::Color(Colors(1 << color.index())));
    Ok(Outcome::of(Bitboard::EMPTY, 1)?)
}

//! "[Objects] gain your choice of [keyword] or [keyword] [duration]": the ability's controller
//! chooses as the effect is applied (see CR 608.2d), and the choice begins as any other
//! continuous effect of a resolving spell or ability does (CR 611.2a).

use vellum_card::effect::ByChoice;
use vellum_card::{Modification, Prompt, Purpose};

use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// [`vellum_card::Effect::ModifyByChoice`]. The controller chooses one of the keywords as the
/// effect is applied (see [CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an
/// effect of a spell or ability offers any choices other than choices already made as part of
/// casting the spell, activating the ability, or otherwise putting the spell or ability on the
/// stack, the player announces these while applying the effect." With nothing to give it to, no
/// one is asked (see [CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)): "If an effect
/// attempts to do something impossible, it does only as much as possible."
#[cold]
#[inline(never)]
pub(crate) fn by_choice_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    by: ByChoice,
) -> Result<Outcome<L>, Stop> {
    if run.permanents(by.objects).slots().is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let you = run.resolution().entry.controller();
    // When every choice is a keyword, keep the keyword-bit encoding that `Purpose::ChooseKeyword`
    // uses; when any choice is not (such as protection from a color), offer each choice by its
    // place in the list (`0..len`). Note: `choices::number_among` / `Prompt` carry no per-option
    // label text.
    let bit = |choice: &Modification| {
        let Modification::AddKeywords(set) = *choice else {
            unreachable!("called only when every choice is AddKeywords");
        };
        u8::try_from(set.0.trailing_zeros()).expect("a keyword's bit fits in a byte")
    };
    let all_keywords = by
        .choices
        .iter()
        .all(|choice| matches!(choice, Modification::AddKeywords(_)));
    let (game, resolution) = run.resolving();
    let at = if all_keywords {
        let chosen = choices::number_among(
            game,
            resolution,
            you,
            by.choices.iter().map(bit),
            Prompt::new(Purpose::ChooseKeyword),
        )?;
        (by.choices.iter().position(|choice| bit(choice) == chosen))
            .expect("an answer among the keywords offered")
    } else {
        let count = u8::try_from(by.choices.len()).expect("choice count fits in a byte");
        let chosen = choices::number_among(
            game,
            resolution,
            you,
            0..count,
            Prompt::new(Purpose::ChooseKeyword),
        )?;
        usize::from(chosen)
    };
    super::instruction(
        run,
        by.objects,
        std::slice::from_ref(&by.choices[at]),
        by.duration,
    )
}

/// [`vellum_card::KeywordEffect::ModifyAtRandom`]: one of the keywords, each as likely, and no
/// player decides. The draw is from the game's randomness, or while a save replays, its record
/// ([`crate::chance`]). With nothing to give it to, nothing is drawn (see CR 609.3).
#[cold]
#[inline(never)]
pub(crate) fn modify_at_random<L: Layout>(
    run: &mut Run<'_, '_, L>,
    by: ByChoice,
) -> Result<Outcome<L>, Stop> {
    if run.permanents(by.objects).slots().is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let player = run.you();
    let last = u32::try_from(by.choices.len() - 1).map_err(|_| Full::here())?;
    let game = run.game();
    let at = crate::chance::random_number(game.state, game.sink, player, 0, last)?;
    let at = usize::try_from(at).map_err(|_| Full::here())?;
    super::instruction(
        run,
        by.objects,
        std::slice::from_ref(&by.choices[at]),
        by.duration,
    )
}

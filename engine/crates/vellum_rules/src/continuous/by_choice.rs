//! "[Objects] gain your choice of [keyword] or [keyword] [duration]": the ability's controller
//! chooses as the effect is applied (see CR 608.2d), and the choice begins as any other
//! continuous effect of a resolving spell or ability does (CR 611.2a).

use vellum_card::effect::ByChoice;
use vellum_card::{Modification, Prompt, Purpose};

use crate::card::Stop;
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
    // Each option is the bit of its keyword, which the load check holds to one.
    let bit = |choice: &Modification| {
        let Modification::AddKeywords(set) = *choice else {
            unreachable!("the load check accepts only keywords to choose among");
        };
        u8::try_from(set.0.trailing_zeros()).expect("a keyword's bit fits in a byte")
    };
    let (game, resolution) = run.resolving();
    let chosen = choices::number_among(
        game,
        resolution,
        you,
        by.choices.iter().map(bit),
        Prompt::new(Purpose::ChooseKeyword),
    )?;
    let at = (by.choices.iter().position(|choice| bit(choice) == chosen))
        .expect("an answer among the keywords offered");
    super::instruction(
        run,
        by.objects,
        std::slice::from_ref(&by.choices[at]),
        by.duration,
    )
}

//! Recover ([CR 702.59]): a triggered ability of a card in a graveyard that lets its owner pay to
//! return the card to their hand as a creature dies, and exiles the card if they don't.
//!
//! [CR 702.59]: https://yawgatog.com/resources/magic-rules/#R70259
//!
//! The ability is [`Ability::recover`], which listens from the graveyard for a creature that its
//! player owns to die. Its effect, [`KeywordEffect::Recover`], asks that player whether to pay
//! the ability's cost: mana with [`Purpose::MayPay`], or half their life with
//! [`Purpose::UnlessPaysLife`]. The game keeps no state for it.
//!
//! Implements: CR 702.59
//!
//! [`Ability::recover`]: vellum_card::Ability::recover
//! [`KeywordEffect::Recover`]: vellum_card::KeywordEffect::Recover
//! [`Purpose::MayPay`]: vellum_card::Purpose::MayPay
//! [`Purpose::UnlessPaysLife`]: vellum_card::Purpose::UnlessPaysLife

use vellum_card::{CostPart, Effect, Objects, Prompt, Purpose};
use vellum_kernel::Number as _;

use crate::card::Flow;
use crate::casting::payment;
use crate::fixed::Full;
use crate::interpret::{Run, no_primitive};
use crate::layout::Layout;

/// "If you do, return this card from your graveyard to your hand."
static RETURN: Effect = Effect::ReturnToHand(Objects::This);

/// "Otherwise, exile this card."
static EXILE: Effect = Effect::Exile(Objects::This);

/// [`KeywordEffect::Recover`](vellum_card::KeywordEffect::Recover) ([CR 702.59a]): "“Recover
/// [cost]” means “When a creature is put into your graveyard from the battlefield, you may pay
/// [cost]. If you do, return this card from your graveyard to your hand. Otherwise, exile this
/// card.”" The cost is the ability's own. A player who can't pay is not asked (see CR 118.3), and
/// the card is exiled. A card that has left the graveyard since the ability triggered is a new
/// object (see CR 400.7), so nothing is asked and nothing moves: of the abilities that three
/// creatures dying together trigger, only the first to resolve does anything.
///
/// [CR 702.59a]: https://yawgatog.com/resources/magic-rules/#R70259a
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(run: &mut Run<'_, '_, L>) -> Flow {
    // The question is about the card that the payment returns.
    let about = run.scene().objects(Objects::This);
    if about.is_empty() {
        return run.carry_out_or_nothing(None);
    }
    let (cost, player) = {
        let resolution = run.resolution();
        (*resolution.ability.cost(), resolution.controller())
    };
    let paid = match cost.parts() {
        [] => {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::MayPay);
            payment::may_pay(game, resolution, player, cost.mana, prompt, about)?
        }
        [CostPart::LifeFor(amount)] => {
            let life = run.scene().amount(**amount)?.to_i64().max(0);
            let life = L::Life::try_from_i64(life).ok_or(Full::here())?;
            let (game, resolution) = run.resolving();
            payment::may_pay_life(game, resolution, player, life, payment::UNLESS_LIFE, about)?
        }
        _ => no_primitive(&cost),
    };
    run.carry_out(if paid { &RETURN } else { &EXILE })
}

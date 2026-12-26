//! The instructions of a game played for ante ([`AnteEffect`]): anting an object, and taking
//! cards back out of the ante zone.
//!
//! Only [`crate::Large`] keeps an ante zone ([`State::KEEPS_ANTE`]), and no table deals a card
//! with these instructions but one for ante, so in [`crate::Small`] they compile to nothing.

use vellum_card::{AnteEffect, Objects};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::stack;
use crate::state::{State, Zone};
use crate::zones;

/// [`KeywordEffect::Ante`](vellum_card::KeywordEffect::Ante).
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &AnteEffect,
) -> Result<Outcome<L>, Full> {
    if !State::<L>::KEEPS_ANTE {
        return Ok(Outcome::NOTHING);
    }
    match *effect {
        AnteEffect::Ante(objects) => ante(run, objects),
        AnteEffect::ReturnFromAnte { except } => return_from_ante(run, except),
    }
}

/// Those of `objects` that can be anted ([CR 407.4]): "The owner of an object is the only player
/// who can ante that object." A card in a library is anted by the player whose library it is,
/// who owns it, and any other object by the player who carries out the instruction.
///
/// [CR 407.4]: https://yawgatog.com/resources/magic-rules/#R4074
pub(in crate::interpret) fn antable<L: Layout>(
    run: &Run<'_, '_, L>,
    objects: Objects,
) -> Bitboard<L::Slot> {
    if !State::<L>::KEEPS_ANTE {
        return Bitboard::EMPTY;
    }
    let (s, you) = (run.state(), run.you());
    run.elsewhere_than(objects, Zone::Ante).filter(|slot| {
        let object = s.object(slot);
        object.zone() == Zone::Library || object.owner() == Some(you)
    })
}

/// "Ante [objects]" ([CR 407.4]): "To ante an object is to put that object into the ante zone
/// from whichever zone it’s currently in." They move together, a spell among them leaving the
/// stack without resolving. The outcome is the cards that are in the ante zone.
///
/// [CR 407.4]: https://yawgatog.com/resources/magic-rules/#R4074
fn ante<L: Layout>(run: &mut Run<'_, '_, L>, objects: Objects) -> Result<Outcome<L>, Full> {
    let objects = antable(run, objects);
    if objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(objects)?;
    let found = run.with_piles(objects);
    let rest = stack::unstack(run.game(), objects, Zone::Ante)?;
    zones::move_all(run.game(), rest, Zone::Ante, Reason::Effect)?;
    Ok(run.now_in(found, Zone::Ante))
}

/// "Put all other cards you own from the ante into your graveyard": the cards in the ante zone
/// that the controller owns, but `except`. The outcome is the cards that left the ante zone,
/// wherever a replacement effect put them.
fn return_from_ante<L: Layout>(
    run: &mut Run<'_, '_, L>,
    except: Objects,
) -> Result<Outcome<L>, Full> {
    let kept = run.scene().objects(except);
    let (s, you) = (run.state(), run.you());
    let cards = (s.ante_zone() & !kept).filter(|slot| s.object(slot).owner() == Some(you));
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(cards)?;
    zones::move_all(run.game(), cards, Zone::Graveyard, Reason::Effect)?;
    let s = run.state();
    let left = cards.filter(|slot| s.object(slot).zone() != Zone::Ante);
    Ok(Outcome::acted_on(s, left))
}

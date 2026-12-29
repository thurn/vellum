//! [`vellum_card::Effect::OneOf`]: "[do this] or [do that]", of which the controller, or the
//! player that [`vellum_card::ChoiceEffect::OneOfBy`] names, chooses one as the spell or ability
//! resolves.
//!
//! Implements: CR 701.55a, CR 701.55b

use vellum_card::{Effect, Players, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::decision::{DecisionKind, Opt};
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use vellum_kernel::UnsignedNumber as _;

/// Which instructions a player is offered.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Offer {
    /// Those that can be done (see CR 608.2d).
    Possible,
    /// Those that can be done, and declining.
    OrNone,
    /// All of them, for a villainous choice ([CR 701.55b]): "While facing a villainous choice, a
    /// player may choose an option that is illegal or impossible. In that case, they perform as
    /// much of the action as is possible. This is an exception to rule 608.2d."
    ///
    /// [CR 701.55b]: https://yawgatog.com/resources/magic-rules/#R70155b
    Every,
}

/// Has the player `player` names choose one of `effects`, any of them if `villainous`. For a player
/// who has left the game another one chooses, an opponent of the controller if there is one (see
/// CR 800.4g).
pub(super) fn by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    effects: &'static [Effect],
    villainous: bool,
) -> Flow {
    let Some(chooser) = run.chooser(player) else {
        return Ok(());
    };
    let offer = if villainous {
        Offer::Every
    } else {
        Offer::Possible
    };
    instruction(run, chooser, effects, offer)
}

/// Has `chooser` choose one of `effects` and carries it out (see [CR 608.2d]): "The player
/// can’t choose an option that’s illegal or impossible". Only the possible ones are offered, by
/// their places among those written, and nothing happens where none is. The outcome is that of the instruction carried out.
///
/// A villainous choice offers them all ([CR 701.55a]): "“[A player] faces a villainous choice —
/// [option A], or [option B]” means “[A player] chooses [option A] or [option B]. Then all actions
/// in the chosen option are performed.”"
///
/// Out of line: only a game with a card that says such an "or" comes here.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 701.55a]: https://yawgatog.com/resources/magic-rules/#R70155a
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    chooser: Seat,
    effects: &'static [Effect],
    offer: Offer,
) -> Flow {
    let mut offered: Vec<u8> = Vec::with_capacity(effects.len());
    for (place, effect) in (0..).zip(effects) {
        if offer == Offer::Every || possible(run, effect)? {
            offered.push(place);
        }
    }
    if offered.is_empty() {
        return run.carry_out_or_nothing(None);
    }
    let optional = offer == Offer::OrNone;
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::OneOf);
    let options = offered
        .into_iter()
        .map(|place| Opt::Number(L::Count::from(place)))
        .chain(optional.then_some(Opt::Done));
    let chosen = choices::option(
        game,
        resolution,
        chooser,
        DecisionKind::Mode,
        options,
        prompt,
        Bitboard::EMPTY,
    )?;
    let Opt::Number(place) = chosen else {
        return run.carry_out_or_nothing(None);
    };
    if optional {
        // The player took the optional action (see CR 603.2h).
        run.took_optional_action()?;
    }
    run.carry_out(&effects[usize::from(place.to_u8_saturating())])
}

/// Whether `effect` can be done at all: a choice of an object needs one to choose, and a door
/// to unlock or lock needs such a door. A sequence is as possible as its first instruction. An
/// instruction that only does nothing, as drawing no cards does, is still possible.
fn possible<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Result<bool, crate::fixed::Full> {
    if let Effect::Sequence([first, ..]) = effect {
        return possible(run, first);
    }
    if let Effect::Choose {
        among,
        optional: false,
        ..
    } = *effect
    {
        return Ok(!run.scene().objects(among).is_empty());
    }
    if let Effect::Doors { rooms, how } = *effect {
        return Ok(!crate::objects::room::doors(run, rooms, how)?.is_empty());
    }
    if let Effect::TurnFaceUp(objects) = *effect {
        let named = run.scene().objects(objects);
        let perms = run.permanents(objects).slots();
        let game = run.game();
        let (s, t) = (&*game.state, game.table);
        let exiled = (named & s.in_zone(crate::state::Zone::Exile))
            .any(|slot| s.object(slot).face().is_face_down());
        let permanent = perms.any(|slot| {
            crate::objects::face_down::can_turn_up(s, t, slot)
                || (s.object(slot).face().is_face_down()
                    && !crate::continuous::rule_change::cant_turn_face_up(s, t, slot)
                    && crate::objects::face_down::hides_instant_or_sorcery(s, t, slot))
        });
        return Ok(exiled || permanent);
    }
    Ok(true)
}

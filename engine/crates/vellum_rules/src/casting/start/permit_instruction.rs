//! Permission instructions (`Effect::PermitCast` and `Effect::PermitCastFreeFor`).
//!
//! Implements: none. Starts casting permissions for `super` (see CR 601.3).

use vellum_card::{CastTerms, Objects, Players};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, no_primitive};
use crate::layout::{Layout, Queue};
use crate::state::Duration;

use super::super::permit::{Beyond, grant};

/// [`Effect::PermitCast`](vellum_card::Effect::PermitCast): "[Player] may cast [cards]
/// [duration]" (see CR 601.3), on the stated terms. A permission addressed to the owners
/// of the affected cards grants each one permission for the cards they own. With `free_matching`
/// it is [`Effect::PermitCastFreeFor`](vellum_card::Effect::PermitCastFreeFor), which lets some
/// of the spells be cast free. The outcome is the cards.
pub(crate) fn permit_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    cards: Objects,
    duration: vellum_card::Duration,
    terms: CastTerms,
    free_matching: bool,
) -> Result<Outcome<L>, Full> {
    let their_owners = player == Players::OwnerOf(cards);
    let player = if their_owners {
        None
    } else {
        let Some(player) = run.one(player) else {
            return Ok(Outcome::NOTHING);
        };
        Some(player)
    };
    let cards = run.scene().objects(cards);
    let duration = match duration {
        // "For as long as you control this creature" (see CR 611.2b): the source holds the
        // permission, which ends as it leaves or changes control.
        vellum_card::Duration::WhileSource(_) => crate::continuous::lasting(duration, run.you()),
        vellum_card::Duration::EndOfTurn => Duration::EndOfTurn,
        vellum_card::Duration::UntilYourNextEndStep => {
            Duration::until_your_next_end_step(run.you())
        }
        vellum_card::Duration::UntilYourNextUpkeep => Duration::until_your_next_upkeep(run.you()),
        vellum_card::Duration::UntilNextEndStep => Duration::UntilNextEndStep,
        vellum_card::Duration::EndOfYourNextTurn => Duration::end_of_your_next_turn(run.you()),
        // "Until your next turn, players may play cards they exiled this way": "you" is the
        // controller of the ability, whoever the player permitted is (see CR 109.5).
        vellum_card::Duration::UntilYourNextTurn => Duration::until_your_next_turn(run.you()),
        // "They may play those cards until the end of their next turn": the player permitted.
        vellum_card::Duration::EndOfTheirNextTurn => {
            Duration::end_of_your_next_turn(player.unwrap_or_else(|| run.you()))
        }
        // "Until that player's next end step, they may play that card": the player permitted.
        vellum_card::Duration::UntilTheirNextEndStep => {
            Duration::until_your_next_end_step(player.unwrap_or_else(|| run.you()))
        }
        vellum_card::Duration::Indefinite => Duration::Indefinite,
        vellum_card::Duration::UntilAnotherExiledWithThis => Duration::UntilAnotherExiled,
        vellum_card::Duration::WhileControlled
        | vellum_card::Duration::WhileAttached
        | vellum_card::Duration::WhileAffectedHas(_)
        | vellum_card::Duration::WhileAffectedTapped
        | vellum_card::Duration::WhileAffectedMatches(_)
        | vellum_card::Duration::UntilTurnedFaceDown
        | vellum_card::Duration::WhileAnyCarriedExiled
        | vellum_card::Duration::WhilePlayerHas(_)
        | vellum_card::Duration::UntilThisCardCastFromExile
        | vellum_card::Duration::WhileAttachedToIt(_)
        | vellum_card::Duration::ControllersNextCombat
        | vellum_card::Duration::ThatCombat
        | vellum_card::Duration::UntilTheirNextTurn(_)
        | vellum_card::Duration::WhileMonarch(_)
        | vellum_card::Duration::DuringTheirNextTurn
        | vellum_card::Duration::EndOfCombat => no_primitive(&duration),
    };
    permit_cards(run, player, cards, duration, terms, free_matching)?;
    Ok(Outcome::acted_on(run.state(), cards))
}

/// Lets `player`, or with none the owner of each, cast the cards of `cards` on the stated
/// terms (see CR 601.3), and with `free_matching` some spells free as well
/// ([`vellum_kernel::state::Permission::free`]). A token, or a copy of a spell, is no card
/// and gets no permission.
pub(crate) fn permit_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Option<Seat>,
    cards: Bitboard<L::Slot>,
    duration: Duration,
    terms: CastTerms,
    free_matching: bool,
) -> Result<(), Full> {
    // "You may cast an instant or sorcery spell from among those exiled cards": the permissions
    // of all the cards share one limit.
    let limit = (terms.max_casts)
        .map(|most| run.state().new_cast_limit(most))
        .transpose()?;
    let beyond = Beyond {
        free_matching,
        limit,
    };
    for &slot in run.in_game_order(cards)?.iter() {
        if run.state().card_behind(slot).is_none() {
            continue;
        }
        let player = player
            .or_else(|| run.state().object(slot).owner())
            .unwrap_or_else(|| run.taker());
        // See CR 701.18b: "To play a card means to play that card as a land or to cast that card
        // as a spell, whichever is appropriate." The permission records whether it plays a land.
        let card = run.state().object_ref(slot);
        let (game, resolution) = run.resolving();
        grant(game, resolution, card, player, duration, terms, beyond)?;
    }
    Ok(())
}

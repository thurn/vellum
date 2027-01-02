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

use super::super::permit::{Beyond, grant, grant_to_exiled_later};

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
    let exiled_with_this = cards == Objects::ExiledWithThis;
    let cards = run.scene().objects(cards);
    let expiry = match duration {
        // "For as long as you control this creature" (see CR 611.2b): the source holds the
        // permission, which ends as it leaves or changes control.
        vellum_card::Duration::WhileSource(_) => {
            Expiry::Fixed(crate::continuous::lasting(duration, run.you()))
        }
        vellum_card::Duration::EndOfTurn => Expiry::Fixed(Duration::EndOfTurn),
        // "Until end of turn, for as long as that card remains on top of your library".
        vellum_card::Duration::WhileTopOfLibrary => Expiry::Fixed(Duration::WhileTopOfLibrary),
        vellum_card::Duration::UntilYourNextEndStep => {
            Expiry::Fixed(Duration::until_your_next_end_step(run.you()))
        }
        vellum_card::Duration::UntilYourNextUpkeep => {
            Expiry::Fixed(Duration::until_your_next_upkeep(run.you()))
        }
        vellum_card::Duration::UntilNextEndStep => Expiry::Fixed(Duration::UntilNextEndStep),
        vellum_card::Duration::EndOfYourNextTurn => {
            Expiry::Fixed(Duration::end_of_your_next_turn(run.you()))
        }
        // "Until your next turn, players may play cards they exiled this way": "you" is the
        // controller of the ability, whoever the player permitted is (see CR 109.5).
        vellum_card::Duration::UntilYourNextTurn => {
            Expiry::Fixed(Duration::until_your_next_turn(run.you()))
        }
        // "They may play those cards until the end of their next turn" (see CR 611.2a): each
        // permitted player gets an expiry on their own next turn.
        vellum_card::Duration::EndOfTheirNextTurn => Expiry::EndOfTheirNextTurn,
        // "Until that player's next end step, they may play that card": each permitted player's
        // own next end step.
        vellum_card::Duration::UntilTheirNextEndStep => Expiry::UntilTheirNextEndStep,
        // "Until end of combat on your next turn" (see CR 611.2a).
        vellum_card::Duration::ThroughNextCombat(whose) => {
            let Some(whose) = run.one(*whose) else {
                return Ok(Outcome::NOTHING);
            };
            Expiry::Fixed(Duration::through_next_turns_combat(whose))
        }
        vellum_card::Duration::Indefinite => Expiry::Fixed(Duration::Indefinite),
        vellum_card::Duration::UntilAnotherExiledWithThis => {
            Expiry::Fixed(Duration::UntilAnotherExiled)
        }
        vellum_card::Duration::WhileControlled
        | vellum_card::Duration::WhileAttached
        | vellum_card::Duration::WhileAffectedHas(_)
        | vellum_card::Duration::WhileAffectedTapped
        | vellum_card::Duration::WhileSourceTappedAnd(_)
        | vellum_card::Duration::WhileAffectedMatches(_)
        | vellum_card::Duration::UntilTurnedFaceDown
        | vellum_card::Duration::WhileAnyCarriedExiled
        | vellum_card::Duration::WhileFirstCarriedRemains
        | vellum_card::Duration::EndOfTurnOrRolled(_)
        | vellum_card::Duration::WhilePlayerHas(_)
        | vellum_card::Duration::WhileSameController
        | vellum_card::Duration::UntilThisCardCastFromExile
        | vellum_card::Duration::WhileAttachedToIt(_)
        | vellum_card::Duration::WhileTapped(_)
        | vellum_card::Duration::ControllersNextCombat
        | vellum_card::Duration::ThatCombat
        | vellum_card::Duration::UntilTheirNextTurn(_)
        | vellum_card::Duration::WhileMonarch(_)
        | vellum_card::Duration::DuringTheirNextTurn
        | vellum_card::Duration::UntilEndOfYourNextUpkeep
        | vellum_card::Duration::EndOfNextTurn
        | vellum_card::Duration::UntilTheirNextUntapStep(_)
        | vellum_card::Duration::UntilPlayerCasts(_)
        | vellum_card::Duration::EndOfCombat => no_primitive(&duration),
    };
    let beyond = permit_cards_with_expiry(run, player, cards, expiry, terms, free_matching)?;
    if exiled_with_this {
        let duration = expiry.for_player(player.unwrap_or_else(|| run.taker()));
        let (game, resolution) = run.resolving();
        grant_to_exiled_later(game, resolution, player, duration, terms, beyond)?;
    }
    Ok(Outcome::acted_on(run.state(), cards))
}

/// How each card's permission expires: either one shared duration, or a duration counted from the
/// turn of the specific player permitted to play that card (see CR 611.2a).
#[derive(Clone, Copy)]
enum Expiry {
    Fixed(Duration),
    EndOfTheirNextTurn,
    UntilTheirNextEndStep,
}

impl Expiry {
    const fn for_player(self, seat: Seat) -> Duration {
        match self {
            Expiry::Fixed(duration) => duration,
            Expiry::EndOfTheirNextTurn => Duration::end_of_your_next_turn(seat),
            Expiry::UntilTheirNextEndStep => Duration::until_your_next_end_step(seat),
        }
    }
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
    permit_cards_with_expiry(
        run,
        player,
        cards,
        Expiry::Fixed(duration),
        terms,
        free_matching,
    )?;
    Ok(())
}

/// [`permit_cards`] with an expiry for each player. Returns what the permissions have beyond
/// `terms`, the limit they share among it.
fn permit_cards_with_expiry<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Option<Seat>,
    cards: Bitboard<L::Slot>,
    expiry: Expiry,
    terms: CastTerms,
    free_matching: bool,
) -> Result<Beyond<L>, Full> {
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
        let duration = expiry.for_player(player);
        // See CR 701.18b: "To play a card means to play that card as a land or to cast that card
        // as a spell, whichever is appropriate." The permission records whether it plays a land.
        let card = run.state().object_ref(slot);
        let (game, resolution) = run.resolving();
        grant(game, resolution, card, player, duration, terms, beyond)?;
    }
    Ok(beyond)
}

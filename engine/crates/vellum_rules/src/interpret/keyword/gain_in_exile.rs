//! Giving cards in exile a triggered or activated ability that the face of the resolving ability grants.
//!
//! The grant is an entry of the Effects store on the card, as an activated ability that a card in a
//! graveyard gains is (`continuous::grants`). It lasts until the card leaves exile, for the card is
//! then a new object (see CR 400.7). While it lasts, the trigger matcher finds the ability on the
//! card (`stack::trigger`), and the card's owner is offered an activated one
//! (`casting::legal::card_grants`).
//!
//! Implements: none. The trigger matcher and the ability's data carry out what it says.

use vellum_card::effect::CardGrant;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Continuous, Duration, GrantRef, Zone};

/// [`KeywordEffect::GainInExile`](vellum_card::KeywordEffect::GainInExile): "It gains [ability]",
/// of each card that `cards` names in exile. A copy or a token is no card, so it is in exile only
/// until state-based actions are checked, and gains nothing. The outcome is the cards that gained
/// it.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    CardGrant { cards, grant }: CardGrant,
) -> Result<Outcome<L>, Full> {
    let named = run.scene().objects(cards);
    let mut gained = Bitboard::EMPTY;
    for slot in named.one_per_stack().sorted(|slot| slot) {
        let s = run.state();
        if s.object(slot).zone() != Zone::Exile || s.card_behind(slot).is_none() {
            continue;
        }
        let (game, resolution) = run.resolving();
        let entry = &resolution.entry;
        let card = entry.card();
        let grant = GrantRef::<L>::on_face(game.table, card, entry.face(), grant).grant;
        let given = Continuous::CardAbility(game.state.object_ref(slot), grant);
        game.state.start_effect(card, given, Duration::Indefinite)?;
        gained.insert(slot);
    }
    Ok(Outcome::acted_on(run.state(), gained))
}

/// [`KeywordEffect::GrantSpellAbility`](vellum_card::KeywordEffect::GrantSpellAbility): "it gains
/// [ability]", of each spell that `cards` names on the stack. The permanent the spell becomes
/// keeps what it gained (see CR 400.7a), so the ability can modify how that permanent enters. The
/// entry ends as the spell leaves the stack (see CR 400.7), after its entering replacements have
/// been read (`replacement::entering`). A spell that has already left the stack gains nothing.
#[cold]
#[inline(never)]
pub(super) fn grant_spell<L: Layout>(
    run: &mut Run<'_, '_, L>,
    CardGrant { cards, grant }: CardGrant,
) -> Result<Outcome<L>, Full> {
    let named = run.scene().objects(cards);
    let mut gained = Bitboard::EMPTY;
    for slot in named.one_per_stack().sorted(|slot| slot) {
        if run.state().object(slot).zone() != Zone::Stack {
            continue;
        }
        let (game, resolution) = run.resolving();
        let entry = &resolution.entry;
        let card = entry.card();
        let grant = GrantRef::<L>::on_face(game.table, card, entry.face(), grant).grant;
        let given = Continuous::CardAbility(game.state.object_ref(slot), grant);
        game.state.start_effect(card, given, Duration::Indefinite)?;
        gained.insert(slot);
    }
    Ok(Outcome::acted_on(run.state(), gained))
}

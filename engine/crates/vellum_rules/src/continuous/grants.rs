//! The abilities a resolving effect grants: one its card lists
//! ([`vellum_card::Modification::Grant`]), or "this card's other abilities"
//! ([`vellum_card::Modification::GrantOthers`]). Also the ability an effect gives a card that is
//! no permanent ([`vellum_card::Effect::GrantCardAbility`]).
//!
//! Implements: none. Carries out what the cards that grant abilities say.

use vellum_card::effect::CardGrant;

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::state::{Continuous, Duration, GrantRef, LayerChange, Zone};

/// A resolving effect keeps the grant of the face it came from, even after
/// its source transforms or leaves the battlefield.
pub(super) fn resolving_grant<L: Layout>(
    run: &mut Run<'_, '_, L>,
    index: vellum_card::GrantIx,
    words: vellum_card::Words,
) -> LayerChange<L> {
    let (game, resolution) = run.resolving();
    let entry = &resolution.entry;
    let grant = crate::state::GrantRef::<L>::on_face(game.table, entry.card(), entry.face(), index);
    LayerChange::Grant(grant.grant, words)
}

/// "This creature gains all activated abilities of that card", of the card whose casting the
/// ability resolving triggered on ([`vellum_card::LentFrom::Carried`]). The effect keeps the card
/// and not the spell, so it lasts though the spell or its permanent leaves. `None` if nothing says
/// which card it was.
#[cold]
#[inline(never)]
pub(super) fn card_loan<L: Layout>(
    run: &Run<'_, '_, L>,
    lent: &vellum_card::Lent,
) -> Option<LayerChange<L>> {
    let spell = run.resolution().entry.info()?.object?;
    Some(LayerChange::LendCard {
        card: run.state().card_cast(spell)?,
        of: spell.slot,
        which: lent.which,
    })
}

/// [`vellum_card::Effect::GrantCardAbility`]: "[cards] gain [ability] until end of turn", an entry
/// on each card in a graveyard, which ends as the card moves (see CR 400.7). The outcome is the
/// cards.
#[cold]
#[inline(never)]
pub(crate) fn card_ability_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    CardGrant { cards, grant }: CardGrant,
) -> Result<Outcome<L>, Full> {
    let cards = run.scene().objects(cards);
    let cards = cards.filter(|slot| run.state().object(slot).zone() == Zone::Graveyard);
    for &slot in run.in_game_order(cards)?.iter() {
        let (game, resolution) = run.resolving();
        let entry = &resolution.entry;
        let card = entry.card();
        let grant = GrantRef::<L>::on_face(game.table, card, entry.face(), grant).grant;
        let given = Continuous::CardAbility(game.state.object_ref(slot), grant);
        game.state.start_effect(card, given, Duration::EndOfTurn)?;
    }
    Ok(Outcome::acted_on(run.state(), cards))
}

/// "It gains this card's other abilities" ([`vellum_card::Modification::GrantOthers`]): each ability the
/// face of the resolving ability grants, and the face's keywords. The effect keeps them for as
/// long as it lasts, wherever the card goes.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the abilities printed on the face of the resolving ability"
)]
#[cold]
#[inline(never)]
pub(super) fn others_of_the_card<L: Layout>(
    run: &mut Run<'_, '_, L>,
    words: vellum_card::Words,
) -> impl Iterator<Item = LayerChange<L>> + use<L> {
    let entry = &run.resolution().entry;
    let (card, face) = (entry.card(), entry.face());
    let printed = run.game().table.def(card).face(face);
    let grants = (0u8..).zip(printed.grants).map(move |(index, _)| index);
    let grants: Vec<_> = grants
        .map(|index| resolving_grant(run, vellum_card::GrantIx::new(index), words))
        .collect();
    let keywords = Some(printed.keywords)
        .filter(|keywords| !keywords.is_empty())
        .map(|keywords| LayerChange::AddKeywords(words.landwalk(keywords)));
    grants.into_iter().chain(keywords)
}

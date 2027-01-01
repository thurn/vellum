//! The abilities a resolving effect grants: one its card lists
//! ([`vellum_card::Modification::Grant`]), or "this card's other abilities"
//! ([`vellum_card::Modification::GrantOthers`]). Also the ability an effect gives a card that is
//! no permanent ([`vellum_card::Effect::GrantCardAbility`]).
//!
//! Implements: none. Carries out what the cards that grant abilities say.

use vellum_card::effect::CardGrant;
use vellum_card::{Lent, LentFrom, Modification, Objects};
use vellum_kernel::abilities::ThisAbility;
use vellum_kernel::reference::Permanents;

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::state::{Continuous, Duration, GrantRef, LayerChange, Zone};

/// A resolving effect keeps the grant of the face it came from, even after
/// its source transforms or leaves the battlefield. One about "the player who cast [this spell]"
/// ([`vellum_card::Trigger::is_about_the_caster`]) keeps that player, whoever controls the spell
/// as it resolves. A copy that was not cast grants the ability about nobody. One that "only you may
/// activate" ([`vellum_card::Ability::only_granter`]) keeps the effect's controller.
pub(super) fn resolving_grant<L: Layout>(
    run: &mut Run<'_, '_, L>,
    index: vellum_card::GrantIx,
    words: vellum_card::Words,
) -> LayerChange<L> {
    let (game, resolution) = run.resolving();
    let (card, face, _) = resolution.text();
    let grant = crate::state::GrantRef::<L>::on_face(game.table, card, face, index);
    let ability = grant.ability(game.table);
    let about = if ability.is_for_granter() {
        // "Only you may activate this ability": the effect keeps who "you" is.
        Some(resolution.entry.controller())
    } else if (ability.trigger()).is_some_and(vellum_card::Trigger::is_about_the_caster) {
        (run.scene().source()).and_then(|spell| run.state().caster_of(spell.slot))
    } else {
        None
    };
    match about {
        Some(player) => LayerChange::GrantAbout {
            grant: grant.grant,
            player,
            words,
        },
        None => LayerChange::Grant(grant.grant, words),
    }
}

/// What the resolving ability says by naming another ability: the loan of `card_loan`, or "this
/// ability" in "This creature loses this ability" ([`Modification::LoseThisAbility`]), the one that
/// is resolving. `None` if nothing is named.
#[cold]
#[inline(never)]
pub(super) fn named<L: Layout>(
    run: &Run<'_, '_, L>,
    modification: Modification,
) -> Option<LayerChange<L>> {
    if let Modification::Lend(lent) = modification {
        return card_loan(run, lent);
    }
    let (card, face, ability) = run.resolution().text();
    Some(LayerChange::LoseThisAbility(ThisAbility {
        card,
        face,
        ability: ability?,
    }))
}

/// "This creature gains all activated abilities of that card", of the card whose casting the
/// ability resolving triggered on ([`vellum_card::LentFrom::Carried`]). The effect keeps the card
/// and not the spell, so it lasts though the spell or its permanent leaves. `None` if nothing says
/// which card it was.
#[cold]
#[inline(never)]
fn card_loan<L: Layout>(run: &Run<'_, '_, L>, lent: &vellum_card::Lent) -> Option<LayerChange<L>> {
    let spell = run.resolution().entry.info()?.object?;
    Some(LayerChange::LendCard {
        card: run.state().card_cast(spell)?,
        of: spell.slot,
        which: lent.which,
        one: None,
    })
}

/// Whether `modification` lends what a target has, which [`start_target_loans`] starts.
pub(super) const fn is_target_loan(modification: &Modification) -> bool {
    matches!(
        modification,
        Modification::Lend(Lent {
            from: LentFrom::Target(_),
            ..
        })
    )
}

/// "This creature gains all activated abilities of target creature until end of turn"
/// ([`vellum_card::LentFrom::Target`]): an effect on each of `permanents` for each activated
/// ability the target has as this begins (see CR 608.2h), so nothing the target does afterwards
/// changes them. An ability that names the card it is printed on means the permanent that has it
/// (see [CR 201.5]): "Text that refers to the object it’s on by name means just that particular
/// object". Nothing starts for a modification of another kind.
///
/// [CR 201.5]: https://yawgatog.com/resources/magic-rules/#R2015
#[cold]
#[inline(never)]
pub(super) fn start_target_loans<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
    modifications: &[Modification],
    duration: Duration,
) -> Result<(), Full> {
    for &modification in modifications {
        let Modification::Lend(&Lent {
            from: LentFrom::Target(spec),
            which,
        }) = modification
        else {
            continue;
        };
        let mut target = run.permanents(Objects::Target(spec));
        let Some(of) = run.state().next_permanent(&mut target) else {
            continue;
        };
        let of = of.slot();
        let game = run.game();
        let (abilities, land_mana) = game.state.activated_now(game.table, of);
        let mut changes: Vec<_> = (abilities.into_iter())
            .map(|(card, one)| LayerChange::LendCard {
                card,
                of,
                which,
                one: Some(one),
            })
            .collect();
        if !land_mana.is_empty() {
            changes.push(LayerChange::AddKeywords(land_mana));
        }
        let mut left = permanents;
        while let Some(permanent) = run.state().next_permanent(&mut left) {
            for &change in &changes {
                let (game, resolution) = run.resolving();
                let given = Continuous::Layer(permanent, change);
                super::start(game, resolution, given, duration)?;
            }
        }
    }
    Ok(())
}

/// Gives each graveyard card in `objects` jump-start for `duration` (see CR 702.133a).
#[cold]
#[inline(never)]
pub(super) fn start_jump_start<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let cards = run
        .scene()
        .objects(objects)
        .filter(|slot| run.state().object(slot).zone() == Zone::Graveyard);
    for &slot in run.in_game_order(cards)?.iter() {
        let (game, resolution) = run.resolving();
        let (card, _, _) = resolution.text();
        let given = Continuous::CardJumpStart(game.state.object_ref(slot));
        game.state.start_effect(card, given, duration)?;
    }
    Ok(Outcome::acted_on(run.state(), cards))
}

/// Gives each graveyard card in `objects` the escape `escape` for `duration` (see CR 702.138a).
#[cold]
#[inline(never)]
pub(super) fn start_escape<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    escape: vellum_card::KeyedGrant,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let number = (run.game().table.keyed_grants().number_of(escape))
        .expect("the game's table numbers each escape that its cards give");
    let cards = run
        .scene()
        .objects(objects)
        .filter(|slot| run.state().object(slot).zone() == Zone::Graveyard);
    for &slot in run.in_game_order(cards)?.iter() {
        let (game, resolution) = run.resolving();
        let (card, _, _) = resolution.text();
        let given = Continuous::CardEscape(game.state.object_ref(slot), number);
        game.state.start_effect(card, given, duration)?;
    }
    Ok(Outcome::acted_on(run.state(), cards))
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
        let (card, face, _) = resolution.text();
        let grant = GrantRef::<L>::on_face(game.table, card, face, grant).grant;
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
    let (card, face, _) = run.resolution().text();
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

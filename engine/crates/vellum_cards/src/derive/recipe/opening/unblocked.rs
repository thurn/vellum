//! Opening positions for an ability activated from hand whose cost returns an unblocked
//! attacker, as ninjutsu's does, whether the card prints the ability or another gives it.

use vellum_card::{
    AbilityKind, CardDef, CostPart, FaceIx, Filter, ManaCost, Modification, Node, ObjectAbility,
};
use vellum_engine::{Seat, TurnStep, Zone};
use vellum_scenario::{Action, P0, Permanent};

use super::Opening;
use super::mana::lands_for_mana_spent;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place, TURN};
use crate::{names, props};

/// Attack with one creature, then activate each such ability once blockers are declared, with
/// exactly the lands its mana cost needs. Such an ability can be activated only in the
/// declare blockers step or later, which no other opening reaches with the card in hand. One
/// attacker and no spare land tell its cost from a neighbour that returns more creatures or
/// costs more, and the lands left untapped from one that costs less.
pub(in crate::derive) fn unblocked_return_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut openings = Vec::new();
    for (index, ability) in def.front().abilities.iter().enumerate() {
        if ability.kind() != AbilityKind::Activated
            || !ability.zones().contains(Zone::Hand)
            || !ability.cost().parts().iter().any(returns_unblocked)
        {
            continue;
        }
        let Some(lands) = lands_for_mana_spent(ability.cost().mana, ManaCost::NONE) else {
            continue;
        };
        let Ok(index) = u8::try_from(index) else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            Place::Hand,
            format!("activate ability {index} after blockers"),
        );
        let mine = &mut opening.start.setup.players[P0.index()];
        mine.permanents = Vec::leak(
            (lands.into_iter())
                .chain([Permanent::new(props::VANILLA.card)])
                .collect(),
        );
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
            Stimulus::Try(Action::activate(P0, def.name, index)),
        ]);
        openings.push(opening);
    }
    openings.extend(given_openings(def));
    openings
}

/// [`unblocked_return_openings`] of the abilities a static ability of `def` gives cards in a hand
/// ([`Modification::GrantToCards`]), as "Each creature card in your hand has ninjutsu {2}{U}{B}."
/// does: `def` is on the battlefield, tapped so that the one attacker is the creature returned, and
/// the card activated is a creature that prints nothing.
fn given_openings(def: &'static CardDef) -> impl Iterator<Item = Opening> {
    let front = def.front();
    let layers = front
        .abilities
        .iter()
        .filter_map(vellum_card::Ability::layer);
    let grants = layers
        .flat_map(|layer| layer.modifications)
        .filter_map(|m| {
            if let Modification::GrantToCards(grant) = m {
                front.grants.get(grant.index())
            } else {
                None
            }
        });
    grants.filter_map(move |ability| {
        if !ability.zones().contains(Zone::Hand)
            || !ability.cost().parts().iter().any(returns_unblocked)
        {
            return None;
        }
        let lands = lands_for_mana_spent(ability.cost().mana, ManaCost::NONE)?;
        let label = "activate an ability given to a card in hand after blockers";
        let mut opening = Opening::new(def, Place::Battlefield(FaceIx::FRONT), label);
        let mine = &mut opening.start.setup.players[P0.index()];
        mine.permanents = Vec::leak(
            (mine.permanents.iter().map(|source| source.tapped()))
                .chain(lands)
                .chain([Permanent::new(props::VANILLA.card)])
                .collect(),
        );
        opening.hand(P0, props::GREEN_CREATURE.card);
        opening.stimuli.extend([
            Stimulus::PassUntil(TURN, TurnStep::DeclareBlockers),
            Stimulus::Try(Action::Activate {
                player: P0,
                card: props::GREEN_CREATURE.card,
                ability: ObjectAbility::CardGrant(0),
            }),
            Stimulus::Keep,
        ]);
        Some(opening)
    })
}

/// `player` attacks with a vanilla creature and activates Higure, the Still Wind's ninjutsu
/// {2}{U}{U} once blockers are declared, for a card that watches such an activation or changes
/// what it costs.
pub(in crate::derive::recipe) fn ninjutsu_opening(
    def: &'static CardDef,
    place: Place,
    player: Seat,
    label: &str,
) -> Opening {
    const NINJA: &str = names::HIGURE_THE_STILL_WIND;
    let mut out = Opening::new(def, place, label);
    out.permanent(player, props::VANILLA.card);
    for _ in 0..4 {
        out.permanent(player, names::ISLAND);
    }
    out.hand(player, NINJA);
    out.admit(def, NINJA);
    let turn = if player == P0 { TURN } else { LAST_TURN };
    out.stimuli.extend([
        Stimulus::PassUntil(turn, TurnStep::DeclareBlockers),
        Stimulus::Try(Action::activate(player, NINJA, 0)),
        Stimulus::Keep,
    ]);
    out
}

/// Whether a cost part returns a chosen permanent that must be an unblocked attacker.
fn returns_unblocked(part: &CostPart) -> bool {
    let CostPart::Chosen(_, chosen) = part else {
        return false;
    };
    let mut unblocked = false;
    chosen.filter.walk(&mut |node| {
        if matches!(node, Node::Filter(Filter::Unblocked)) {
            unblocked = true;
        }
    });
    unblocked
}

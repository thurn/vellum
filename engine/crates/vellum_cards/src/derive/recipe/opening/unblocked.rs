//! Opening positions for an ability activated from hand whose cost returns an unblocked
//! attacker, as ninjutsu's does.

use vellum_card::{AbilityKind, CardDef, CostPart, Filter, ManaCost, Node};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, Permanent};

use super::Opening;
use super::mana::lands_for_mana_spent;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::props;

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
    openings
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

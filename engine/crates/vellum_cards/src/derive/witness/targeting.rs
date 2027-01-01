//! What the targets of an ability ask a starting position to hold.

use vellum_card::words::Words;
use vellum_card::{Filter, Node, Subtype};
use vellum_engine::card::{Ability, Players, TargetKind, Types};

pub(super) fn targets_a_spirit_card_of_yours(ability: &Ability) -> bool {
    ability.targets().iter().any(|spec| {
        let mut yours = false;
        let mut spirit = false;
        spec.filter.walk(&mut |node| match node {
            Node::Filter(Filter::Whose(Players::You | Players::YouAnd(Players::EachTeammate))) => {
                yours = true;
            }
            Node::Filter(Filter::SubtypeWord(word)) => {
                spirit |= word.read(&Words::NONE) == Subtype::Spirit;
            }
            _ => {}
        });
        yours && spirit && spec.kind == TargetKind::GraveyardCard
    })
}

pub(super) fn targets_a_creature_card_of_yours(ability: &Ability) -> bool {
    ability.targets().iter().any(|spec| {
        let mut yours = false;
        spec.filter.walk(&mut |node| {
            if let Node::Filter(Filter::Whose(
                Players::You | Players::YouAnd(Players::EachTeammate),
            )) = node
            {
                yours = true;
            }
        });
        yours && targets_a_creature_card(ability)
    })
}

pub(super) fn targets_a_creature_card(ability: &Ability) -> bool {
    ability.targets().iter().any(|spec| {
        let mut creature = false;
        spec.filter.walk(&mut |node| {
            if let Node::Filter(Filter::Types(types)) = node {
                creature |= types.intersects(Types::CREATURE);
            }
        });
        spec.kind == TargetKind::GraveyardCard && creature
    })
}

/// Whether `ability` targets a token, which no card of a starting position is.
pub(super) fn targets_a_token(ability: &Ability) -> bool {
    ability.targets().iter().any(|spec| {
        spec.filter == Filter::Token
            || matches!(spec.filter, Filter::All(parts) if parts.contains(&Filter::Token))
    })
}

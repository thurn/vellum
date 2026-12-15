//! What makes a card worth playing with a creature of player 0's own: a static ability over
//! the creatures its controller controls, or a casting option that sacrifices one.

use vellum_card::Node;
use vellum_engine::Zone;
use vellum_engine::card::{
    Ability, CardDef, CostAction, CostPart, Filter, Objects, Players, Types,
};

/// Whether a casting option of a face sacrifices a creature, as Vicious Offering's "Kicker—
/// Sacrifice a creature" and casualty do: a creature of the caster's lets the option be
/// chosen, and the casts with and without it both play.
pub(super) fn sacrifices_a_creature_to_cast(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.casting.iter().flat_map(|option| option.parts()))
        .any(|part| {
            matches!(part, CostPart::Chosen(CostAction::Sacrifice, chosen)
                if matches!(chosen.filter, Filter::Types(types) if types.intersects(Types::CREATURE)))
        })
}

/// Whether a static ability affects creatures its controller controls.
pub(super) fn affects_own_creatures(ability: &Ability) -> bool {
    let Some(Objects::All {
        zone: Zone::Battlefield,
        filter,
    }) = ability.layer().map(|layer| layer.affected)
    else {
        return false;
    };
    let mut creature = false;
    let mut own = false;
    filter.walk(&mut |node| match node {
        Node::Filter(Filter::Types(types)) => creature |= types.intersects(Types::CREATURE),
        Node::Filter(Filter::Whose(Players::You)) => own = true,
        _ => {}
    });
    creature && own
}

/// A face may require its caster to have cast another spell this turn.
pub(super) fn needs_prior_spell(def: &CardDef) -> bool {
    def.faces.iter().any(|face| {
        face.cast_condition.is_some_and(|c| {
            c.any(&|part| *part == vellum_card::Condition::CAST_ANOTHER_SPELL_THIS_TURN)
        })
    })
}

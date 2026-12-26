//! Whether an ability says that it reads what its cost took.

use crate::CARDS;

/// The engine records what an ability's cost took only if [`vellum_card::Ability::names_paid`] says
/// that the ability reads it, so that answer must find every place the walk of its effect finds.
/// Dina, Soul Steeper got +0/+0 while it missed the amounts inside a modification.
#[test]
fn every_effect_that_reads_what_its_cost_took_says_so() {
    let cards = CARDS.cards().iter().copied();
    let defs = cards.flat_map(|card| std::iter::once(card).chain(card.tokens.iter().copied()));
    let mut missed = Vec::new();
    for def in defs {
        for face in def.faces {
            for ability in face.abilities.iter().chain(face.grants) {
                let vellum_card::Behavior::Data(effect) = ability.body() else {
                    continue;
                };
                let mut reads = false;
                effect.walk(&mut |node| {
                    reads |= matches!(
                        node,
                        vellum_card::Node::Objects(vellum_card::Objects::Paid(_))
                    );
                });
                if reads && !effect.names_paid() {
                    missed.push(def.name);
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

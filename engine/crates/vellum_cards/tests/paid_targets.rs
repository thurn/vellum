//! Every implemented spell that names a target only in what it does "if this spell was kicked",
//! or if another cost was paid, says so of the target too ([`TargetSpec::if_paid`]). Without it
//! the spell asks for the target however it was cast (see CR 702.33g). A target named only in
//! what the spell does if the cost was not paid says that ([`TargetSpec::unless_paid`], see
//! CR 601.2c).

use vellum_card::{
    Ability, AbilityKind, Behavior, CastingKind, Condition, Effect, Node, Objects, Players, SpecIx,
    TargetSpec,
};
use vellum_cards::CARDS;

/// How many times `effect` names the target `ix`.
fn mentions(effect: &Effect, ix: SpecIx) -> usize {
    let mut count = 0;
    let mut visit = |node: Node<'_>| {
        count += usize::from(match node {
            Node::Objects(Objects::Target(at)) | Node::Players(Players::Target(at)) => *at == ix,
            _ => false,
        });
    };
    effect.walk(&mut visit);
    // The walk leaves out the rule change an effect starts, as "target creature can't block".
    if let Some(rule) = effect.starts() {
        rule.walk(&mut visit);
    }
    count
}

/// The cost without which `effect` never names the target `ix`: every mention of it is in the
/// instructions for when that cost was paid.
fn needed_cost(effect: &Effect, ix: SpecIx) -> Option<CastingKind> {
    let all = mentions(effect, ix);
    (CastingKind::ALL.into_iter()).find(|&kind| {
        all > 0
            && effect.any(&|each| {
                matches!(each, Effect::If { condition: Condition::Paid(paid), then, .. }
                    if *paid == kind && mentions(then, ix) == all)
            })
    })
}

/// The cost with which `effect` never names the target `ix`: every mention of it is in the
/// instructions for when that cost was not paid.
fn barring_cost(effect: &Effect, ix: SpecIx) -> Option<CastingKind> {
    let all = mentions(effect, ix);
    (CastingKind::ALL.into_iter()).find(|&kind| {
        all > 0
            && effect.any(&|each| {
                matches!(each, Effect::If { condition: Condition::Paid(paid), otherwise: Some(otherwise), .. }
                    if *paid == kind && mentions(otherwise, ix) == all)
            })
    })
}

/// The effect and targets of a spell ability, or of each of its modes.
fn bodies(ability: &Ability) -> Vec<(&'static Effect, &'static [TargetSpec])> {
    if let Some(modal) = ability.modes() {
        return (modal.modes.iter())
            .map(|mode| (mode.effect, mode.targets))
            .collect();
    }
    match ability.body() {
        Behavior::Data(effect) => vec![(effect, ability.targets())],
        Behavior::Custom(_) => Vec::new(),
    }
}

#[test]
fn a_target_named_only_if_a_cost_was_paid_is_chosen_only_then() {
    let mut wrong = Vec::new();
    let mut found = 0;
    for &card in CARDS.cards() {
        let spells = (card.faces.iter())
            .flat_map(|face| face.abilities)
            .filter(|ability| ability.kind() == AbilityKind::Spell);
        for (effect, targets) in spells.flat_map(bodies) {
            for (i, spec) in (0u8..).zip(targets) {
                let needed = needed_cost(effect, SpecIx::new(i));
                found += usize::from(needed.is_some());
                if spec.if_paid != needed {
                    wrong.push(format!(
                        "{}: target {i} is named only if {needed:?} was paid, but its spec says {:?}",
                        card.name, spec.if_paid
                    ));
                }
                let barred = barring_cost(effect, SpecIx::new(i));
                if spec.unless_paid != barred {
                    wrong.push(format!(
                        "{}: target {i} is named only if {barred:?} was not paid, but its spec says {:?}",
                        card.name, spec.unless_paid
                    ));
                }
            }
        }
    }
    assert!(found > 0, "no card names a target only if a cost was paid");
    assert!(
        wrong.is_empty(),
        "give each target `.if_paid(..)` or `.unless_paid(..)` of the cost it needs:\n{}",
        wrong.join("\n")
    );
}

/// The engine records what a cost took only for an ability that [`Ability::names_paid`] says reads
/// it ([`Objects::Paid`]), and refuses one whose cost it can't keep that of. A reference that this
/// misses, in a filter say, is silently empty as the ability resolves. The walk of an ability
/// visits every expression in it, so the two agree.
#[test]
fn every_reference_to_what_a_cost_took_is_counted() {
    let mut missed = Vec::new();
    for def in CARDS.cards() {
        for face in def.faces {
            for ability in face.abilities.iter().chain(face.grants) {
                let mut reads = false;
                ability.walk(&mut |node| {
                    reads |= matches!(node, Node::Objects(Objects::Paid(_)));
                });
                let kept = matches!(ability.kind(), AbilityKind::Activated | AbilityKind::Spell);
                if kept && reads && !ability.names_paid() {
                    missed.push(def.name);
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

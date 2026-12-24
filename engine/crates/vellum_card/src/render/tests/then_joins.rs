use crate::SpecIx;
use crate::effect::Recipients;
use crate::prelude::{
    Ability, Amount, Effect, TargetSpec, counter, deal_damage_to_any_target, discard_at_random,
    draw, may, mill, return_to_hand, sequence, target, you,
};
use crate::render::render_ability;

/// Fuel for the Cause: "Counter target spell, then proliferate."
#[test]
fn a_counter_then_proliferate_is_one_sentence() {
    static SPELL: TargetSpec = TargetSpec::spell();
    static SEQ: Effect = sequence(&[counter(target()), Effect::Proliferate]);
    let ability = Ability::spell().target(&SPELL).effect(&SEQ);
    assert_eq!(
        render_ability(&ability),
        "Counter target spell, then proliferate."
    );
}

/// Ring of Renewal: "Discard a card at random, then draw two cards."
#[test]
fn a_random_discard_then_draw_is_one_sentence() {
    static SEQ: Effect = sequence(&[discard_at_random(you(), Amount::Fixed(1)), draw(you(), 2)]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&SEQ)),
        "Discard a card at random, then draw two cards."
    );
}

/// Contrast: a targeted optional return after a mill is never joined, because Oracle's choice
/// happens on resolution and names no target.
#[test]
fn a_targeted_optional_return_after_a_mill_stays_separate() {
    static SPELL: TargetSpec = TargetSpec::spell();
    static SEQ: Effect = sequence(&[mill(you(), 2), may(you(), &return_to_hand(target()))]);
    let ability = Ability::spell().target(&SPELL).effect(&SEQ);
    assert!(!render_ability(&ability).contains("cards, then you may"));
}

/// Arc Trail: "~ deals 2 damage to any target and 1 damage to any other target."
#[test]
fn damage_to_a_second_target_shares_the_sentence() {
    static TARGETS: [TargetSpec; 2] = [
        TargetSpec::any_target(),
        TargetSpec::any_target().distinct(),
    ];
    static SEQ: Effect = sequence(&[
        deal_damage_to_any_target(2),
        Effect::DealDamage {
            to: Recipients::target(SpecIx::new(1)),
            amount: Amount::Fixed(1),
        },
    ]);
    assert_eq!(
        render_ability(&Ability::spell().targeting(&TARGETS).effect(&SEQ)),
        "This spell deals 2 damage to any target and 1 damage to any other target."
    );
}

/// Goblin Lore: "Draw four cards, then discard three cards at random."
#[test]
fn a_draw_then_random_discard_is_one_sentence() {
    static SEQ: Effect = sequence(&[draw(you(), 4), discard_at_random(you(), Amount::Fixed(3))]);
    assert_eq!(
        render_ability(&Ability::spell().effect(&SEQ)),
        "Draw four cards, then discard three cards at random."
    );
}

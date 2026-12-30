use super::*;
use crate::ManaGain;
use crate::characteristics::Keywords;
use crate::continuous::Modification;
use crate::effect::Objects;

/// "As long as you do" is no static ability: nothing was done before it. In a card's
/// `static` the same assertion stops the build.
#[test]
#[should_panic(expected = "a static ability has no targets")]
fn a_static_ability_that_needs_a_resolution_is_refused() {
    let _ = Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Did),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    });
}

/// A kind holds only what it has: each of these is a build failure in a card's `static`.
#[test]
#[should_panic(expected = "only a spell, activated or triggered ability has targets")]
fn a_replacement_with_targets_is_refused() {
    let _ = Ability::replacing(&Replacement::ENTERS_TAPPED).targeting(&[]);
}

#[test]
#[should_panic(expected = "a mana ability's is what it")]
fn a_mana_ability_with_another_effect_is_refused() {
    let _ = Ability::tap_for_mana(ManaSet::one(crate::ManaColor::Blue)).effect(&Effect::NOTHING);
}

#[test]
fn a_mana_ability_adds_what_it_produces() {
    let produces = ManaSet::one(crate::ManaColor::Green);
    let ability = Ability::tap_for_mana(produces);
    assert!(matches!(
        ability.body(),
        Behavior::Data(Effect::Mana(ManaGain::Choice { mana, .. })) if *mana == produces
    ));
}

#[test]
fn custom_gives_back_only_the_type_it_was_made_of() {
    static BODY: fn() -> u8 = || 7;
    let custom = Custom::new(&BODY, &Says::NOTHING);
    assert_eq!(custom.get::<fn() -> u8>().map(|body| body()), Some(7));
    assert!(custom.get::<u8>().is_none());
}

/// An ability [`Ability::mana`] makes has the one term its set says, and one
/// [`Ability::mana_of`] makes has its terms and no set.
#[test]
fn a_mana_ability_holds_its_product_as_terms() {
    use crate::ManaColor::{Blue, Colorless, White};
    static SIGNET: [Term; 2] = [Term::one(White), Term::one(Blue)];
    let crypt = Ability::tap_for_mana(ManaSet::of(Colorless, 2));
    assert_eq!(crypt.product(), &[Term::of(Colorless, 2)]);
    assert_eq!(crypt.produces(), ManaSet::of(Colorless, 2));
    assert_eq!(crypt.product()[0].as_set(), Some(crypt.produces()));
    let signet = Ability::mana_of(Cost::TAP, &SIGNET);
    assert_eq!(signet.product().len(), 2);
    assert_eq!(signet.produces(), ManaSet::NONE);
    assert!(signet.targets().is_empty());
    assert!(matches!(
        signet.body(),
        Behavior::Data(Effect::Mana(ManaGain::Product { .. }))
    ));
    // No ability but a mana ability has a product.
    assert!(Ability::spell().product().is_empty());
}

#[test]
#[should_panic(expected = "use `Ability::mana`")]
fn a_product_one_set_says_is_refused() {
    static TWO_BLUE: [Term; 1] = [Term::of(crate::ManaColor::Blue, 2)];
    let _ = Ability::mana_of(Cost::TAP, &TWO_BLUE);
}

/// "When this creature dies, if it was enchanted" asks once, as the creature dies (see CR 603.10a).
/// An ability that triggers on another object, or on no departure, asks about its source again as
/// it resolves (see CR 603.4), since that may have changed.
#[test]
fn a_departure_settles_what_was_attached() {
    use crate::{Filter, Subject, Trigger, TriggerEvent};
    static THIS_ENCHANTED: Condition =
        Condition::Is(Objects::This, Filter::Enchanted { ours: false });
    static UNDER_YOUR_AURA: Condition = Condition::Is(Objects::TriggeredOn, Filter::EnchantedByYou);
    static IS_TAPPED: Condition = Condition::Is(Objects::This, Filter::Tapped);
    static ANOTHER_DIES: Trigger = Trigger::of(TriggerEvent::Dies, Subject::Another(Filter::Any));
    let settled = |trigger: &'static Trigger, condition: &'static Condition| {
        Ability::triggered(trigger)
            .only_if(condition)
            .condition_settled_at_trigger()
    };
    assert!(settled(&Trigger::DIES, &THIS_ENCHANTED));
    assert!(settled(&Trigger::LEAVES, &THIS_ENCHANTED));
    assert!(settled(&ANOTHER_DIES, &UNDER_YOUR_AURA));
    assert!(!settled(&ANOTHER_DIES, &THIS_ENCHANTED));
    assert!(!settled(&Trigger::ENTERS, &THIS_ENCHANTED));
    assert!(!settled(&Trigger::DIES, &IS_TAPPED));
}

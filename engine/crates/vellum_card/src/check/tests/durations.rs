//! The checks of an effect that lasts while an attachment stays on what it affects, and of a card
//! put onto the battlefield attached to a permanent its controller chooses.

use super::*;
use crate::effect::build::{modify, onto_battlefield, put_onto_attached};
use crate::{Modification, Subject};

const TRIGGER: Trigger = Trigger::becomes_attached(Subject::This, &Filter::Any);

/// Only a change of control or a copy lasts so, and what became attached is named only by an
/// ability that triggers as it does.
#[test]
fn only_control_and_copies_last_while_an_attachment_stays() {
    const WHILE: Duration = Duration::WhileAttachedToIt(&Objects::Carried);
    const CONTROL: Effect = modify(Objects::TriggeredOn, &[Modification::Control], WHILE);
    const LARGER: Effect = modify(Objects::TriggeredOn, &[Modification::ModifyPt(1, 1)], WHILE);
    const OTHER: Effect = modify(
        Objects::TriggeredOn,
        &[Modification::Control],
        Duration::WhileAttachedToIt(&Objects::TriggeredOn),
    );
    const ATTACHED: &[Ability] = &[Ability::triggered(&TRIGGER).effect(&CONTROL)];
    const ENTERS: &[Ability] = &[Ability::triggered(&Trigger::ENTERS).effect(&CONTROL)];
    const PUMPS: &[Ability] = &[Ability::triggered(&TRIGGER).effect(&LARGER)];
    const KEPT_BY_HOST: &[Ability] = &[Ability::triggered(&TRIGGER).effect(&OTHER)];
    assert_eq!(checked(ATTACHED), Ok(()));
    assert_eq!(checked(ENTERS), Err(Malformed::Carried));
    assert_eq!(checked(PUMPS), Err(Malformed::WhileAttachedToIt));
    assert_eq!(checked(KEPT_BY_HOST), Err(Malformed::WhileAttachedToIt));
}

/// The player chooses one host, so the effect puts one card there.
#[test]
fn one_card_enters_attached() {
    const CARD: TargetSpec = TargetSpec::graveyard_card(Filter::Any);
    const ONE: &[Ability] = &[Ability::spell().target(&CARD).effect(&put_onto_attached(
        &onto_battlefield(target()),
        &Filter::Any,
    ))];
    const SET: &[Ability] = &[Ability::spell().effect(&put_onto_attached(
        &onto_battlefield(Objects::ExiledWithThis),
        &Filter::Any,
    ))];
    assert_eq!(checked(ONE), Ok(()));
    assert_eq!(checked(SET), Err(Malformed::PutOntoAttached));
}

/// "It's a Treasure artifact with "..."": the ability a permanent enters with is one its face
/// lists, also when it enters attached.
#[test]
fn an_ability_a_permanent_enters_with_is_listed_on_the_face() {
    const CARD: TargetSpec = TargetSpec::graveyard_card(Filter::Any);
    const RETURNED: crate::PutOnto = crate::PutOnto {
        changed: &[
            Modification::SetTypes(crate::Types::ARTIFACT),
            Modification::SetSubtype(crate::Subtype::Treasure),
            Modification::grant(0),
        ],
        ..onto_battlefield(target())
    };
    const LOOSE: &[Ability] = &[Ability::spell()
        .target(&CARD)
        .effect(&Effect::PutOntoBattlefield(&RETURNED))];
    const ATTACHED: &[Ability] = &[Ability::spell()
        .target(&CARD)
        .effect(&put_onto_attached(&RETURNED, &Filter::Any))];
    const GRANTS: &[Ability] = &[Ability::tap_for_mana(crate::ManaSet::any_color(1))];
    let with_grant = |abilities| {
        let face: &'static Face =
            Box::leak(Box::new(Face::EMPTY.abilities(abilities).grants(GRANTS)));
        CardDef {
            name: "Test",
            shape: Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check()
    };
    for abilities in [LOOSE, ATTACHED] {
        assert_eq!(checked(abilities), Err(Malformed::Grant));
        assert_eq!(with_grant(abilities), Ok(()));
    }
}

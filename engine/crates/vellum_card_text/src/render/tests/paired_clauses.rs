//! Clauses that two or more entries of a definition share, said once as Oracle text says them.

use super::{one_face, render};
use crate::prelude::{
    Ability, CardDef, Effect, Face, LayerSpec, Modification, Objects, Trigger, Types,
    YOU_CONTROL_YOUR_COMMANDER, draw, manifest_dread, permanents, sequence, when_enters,
    whenever_attacks, you,
};
use crate::render::render_ability;
use crate::{Subject, TriggerEvent};

#[test]
fn manifesting_dread_two_times_in_a_row_is_twice() {
    static TWICE: Effect = sequence(&[manifest_dread(you()), manifest_dread(you())]);
    static ONCE: Effect = manifest_dread(you());
    assert_eq!(
        render_ability(&when_enters(&TWICE)),
        "When this permanent enters, manifest dread twice."
    );
    assert_eq!(
        render_ability(&when_enters(&ONCE)),
        "When this permanent enters, manifest dread."
    );
}

#[test]
fn three_events_with_one_effect_are_one_list() {
    static DRAW: Effect = draw(you(), 1);
    static TARGETED: Trigger = Trigger::of(TriggerEvent::BecomesTargetOfSpell, Subject::This);
    static CREATURE: CardDef = one_face(
        "Test Skitterer",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            whenever_attacks(&DRAW),
            Ability::triggered(&Trigger::BLOCKS)
                .effect(&DRAW)
                .in_paragraph_before(),
            Ability::triggered(&TARGETED)
                .effect(&DRAW)
                .in_paragraph_before(),
        ])],
    );
    assert_eq!(
        render(&CREATURE),
        "Whenever this creature attacks, blocks, or becomes the target of a spell, draw a card."
    );
}

#[test]
fn a_lieutenant_says_its_condition_once() {
    static BONUS: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(YOU_CONTROL_YOUR_COMMANDER),
        modifications: &[Modification::ModifyPt(2, 2)],
    };
    static SHARED: LayerSpec = LayerSpec {
        affected: permanents(crate::Filter::Types(Types::CREATURE)),
        condition: Some(YOU_CONTROL_YOUR_COMMANDER),
        modifications: &[Modification::ModifyPt(1, 1)],
    };
    static CREATURE: CardDef = one_face(
        "Test Lieutenant",
        &[Face::EMPTY.types(Types::CREATURE).abilities(&[
            Ability::static_ability(&BONUS).lieutenant(),
            Ability::static_ability(&SHARED).in_paragraph_before(),
        ])],
    );
    assert_eq!(
        render(&CREATURE),
        "Lieutenant — As long as you control your commander, this creature gets +2/+2 and \
         all creatures get +1/+1."
    );
}

//! "When you cycle this card" works where the card is once it has been cycled
//! ([`Malformed::CycledThis`]).

use crate::ability::Ability;
use crate::check::Malformed;
use crate::definition::{CardDef, Face, Shape};
use crate::effect::Effect;
use crate::effect::build::{draw, you};
use crate::trigger::Trigger;

const DRAW: Effect = draw(you(), 1);

fn check(ability: Ability) -> Result<(), Malformed> {
    let abilities: &'static [Ability] = Box::leak(Box::new([ability]));
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(abilities)));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

#[test]
fn a_cycled_card_triggers_from_the_graveyard_or_exile() {
    assert_eq!(check(Ability::when_cycled(&DRAW)), Ok(()));
    assert_eq!(
        check(Ability::triggered(&Trigger::CYCLED).effect(&DRAW)),
        Err(Malformed::CycledThis)
    );
}

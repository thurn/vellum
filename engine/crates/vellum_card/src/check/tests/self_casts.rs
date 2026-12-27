//! Permission to cast a card from the zone it is in, which the rules ask of a graveyard alone.

use super::*;

fn checked(ability: Ability) -> Checked {
    let abilities: &'static [Ability] = Box::leak(Box::new([ability]));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: Box::leak(Box::new([Face::EMPTY
            .types(Types::CREATURE)
            .abilities(abilities)])),
        tokens: &[],
    }
    .check()
}

#[test]
fn a_card_casts_itself_by_an_ability_only_from_a_graveyard() {
    assert_eq!(checked(Ability::cast_self_from(Zone::Graveyard)), Ok(()));
    assert!(matches!(
        checked(Ability::cast_self_from(Zone::Exile)),
        Err(Malformed::NotYet(_))
    ));
}

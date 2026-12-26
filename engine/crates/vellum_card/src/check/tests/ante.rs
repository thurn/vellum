//! A card with an ante instruction says that only a game for ante may have it (CR 407.3).

use crate::ability::Ability;
use crate::check::Malformed;
use crate::definition::{CardDef, Face, Shape};
use crate::effect::{AnteEffect, Effect, KeywordEffect, Objects};

const ANTE_THIS: Ability = Ability::spell().effect(&Effect::Keyword(&KeywordEffect::Ante(
    &AnteEffect::Ante(Objects::This),
)));

const fn test(faces: &'static [Face]) -> CardDef {
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces,
        tokens: &[],
    }
}

#[test]
fn an_ante_instruction_needs_the_clause_that_keeps_it_out_of_other_games() {
    static WITHOUT: CardDef = test(&[Face::EMPTY.abilities(&[ANTE_THIS])]);
    static WITH: CardDef = test(&[Face::EMPTY.abilities(&[Ability::ONLY_FOR_ANTE, ANTE_THIS])]);
    assert_eq!(WITHOUT.check(), Err(Malformed::Ante));
    assert_eq!(WITH.check(), Ok(()));
}

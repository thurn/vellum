//! Recover's keyword line for each form of its cost, against Coldsnap's Oracle text.

use super::{one_face, render};
use crate::mana;
use crate::prelude::{Ability, Amount, CardDef, Cost, CostPart, Face, Players, Types};

/// Sun's Bounty: a mana cost follows the keyword after a space.
#[test]
fn recover_of_mana_renders_its_cost_and_reminder() {
    static BOUNTY: CardDef = one_face(
        "Test Bounty",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&[Ability::recover(Cost::mana(mana("{1}{W}")))])],
    );
    assert_eq!(
        render(&BOUNTY),
        "Recover {1}{W} (When a creature is put into your graveyard from the battlefield, you may \
         pay {1}{W}. If you do, return this card from your graveyard to your hand. Otherwise, \
         exile this card.)"
    );
}

/// Garza's Assassin: half your life follows a dash as a sentence, and a creature card says
/// "another creature".
#[test]
fn recover_of_half_your_life_renders_after_a_dash() {
    static ASSASSIN: CardDef = one_face(
        "Test Assassin",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::recover(Cost::part(&CostPart::LifeFor(
                &Amount::Half {
                    of: &Amount::Life(Players::You),
                    round_up: true,
                },
            )))])],
    );
    assert_eq!(
        render(&ASSASSIN),
        "Recover\u{2014}Pay half your life, rounded up. (When another creature is put into your \
         graveyard from the battlefield, you may pay half your life, rounded up. If you do, \
         return this card from your graveyard to your hand. Otherwise, exile this card.)"
    );
}

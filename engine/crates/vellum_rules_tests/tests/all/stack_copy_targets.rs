//! Copies of a spell, each aimed at a token of one stack.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{destroy, target};
use vellum_card::{Ability, CardDef, Face, Filter, TargetSpec, Types};
use vellum_kernel::state::Zone;

use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, Seat, apply,
};

use super::LAND;
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};

static DEMONSTRATED: CardDef = CardDef {
    name: "Test Demonstrated Destroy",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities: &[
            Ability::DEMONSTRATE,
            Ability::spell()
                .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
                .effect(&destroy(target())),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static TOKEN: CardDef = CardDef {
    name: "Test Aimed Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &DEMONSTRATED, &TOKEN]);

const DECK: &Decklist = &[
    (52, "Test Land"),
    (4, "Test Demonstrated Destroy"),
    (4, "Test Aimed Token"),
];

#[test]
fn a_second_copy_may_name_the_token_the_first_one_split_off() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let caster = refresh_and_decide(&t, &mut s).player;
    let other = *Seat::ALL.iter().find(|&&seat| seat != caster).unwrap();
    let stack = put_token_stack_on_battlefield(&t, &mut s, other, &TOKEN, 7);
    let spell = *(s.library(caster).iter())
        .find(|&&slot| s.definition_name(&t, slot) == "Test Demonstrated Destroy")
        .unwrap();
    s.move_object(
        &mut vellum_kernel::event::Sink::off(),
        spell,
        Zone::Hand,
        vellum_kernel::zone::Place::Top,
    )
    .unwrap();
    let mut x = Scratch::new();
    let mut cast = false;
    let mut aimed = Vec::new();
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if cast && d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let options: Vec<_> = (0..d.len())
            .map(|i| d.candidates.option(Choice::at(i)))
            .collect();
        // The last target offered, which for a stack is one of its tokens.
        let choice = match d.kind {
            DecisionKind::Target => {
                aimed.push(d.player);
                d.len() - 1
            }
            _ => options
                .iter()
                .position(|option| match option {
                    Some(Opt::Cast { slot, .. }) => !cast && *slot == spell,
                    Some(Opt::Yes) => true,
                    _ => false,
                })
                .or_else(|| options.iter().position(|o| matches!(o, Some(Opt::Pass))))
                .unwrap_or(0),
        };
        cast |= matches!(options.get(choice), Some(Some(Opt::Cast { .. })));
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(choice));
    }
    assert_eq!(aimed.len(), 2, "both copies, {stack:?}");
    let left: u64 = (s.battlefield().iter())
        .map(|&slot| s.multiplicity(slot))
        .sum();
    // The spell's own token, and the one both copies name.
    assert_eq!(left, 5);
}

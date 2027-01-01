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
fn every_target_offered_to_a_copy_is_on_the_battlefield() {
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
        eprintln!("{:?} {:?} {options:?}", d.kind, d.player);
        for &slot in s.battlefield() {
            if s.multiplicity(slot) > 1 || s.definition_name(&t, slot) == "Test Aimed Token" {
                eprintln!("  token {slot:?} x{}", s.multiplicity(slot));
            }
        }
        for entry in s.stack() {
            eprintln!("  entry {:?} {:?} {:?}", entry.controller(), entry.spell(), entry.targets.as_slice());
        }
        for option in options.iter().flatten() {
            if let Opt::Object(slot) = option {
                assert_eq!(s.object(*slot).zone(), Zone::Battlefield, "{options:?}");
            }
        }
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
    assert_eq!(aimed.len(), 3, "the spell and both copies, {stack:?}");
    let left: u64 = (s.battlefield().iter())
        .map(|&slot| s.multiplicity(slot))
        .sum();
    assert!(left < 7, "{left}");
}

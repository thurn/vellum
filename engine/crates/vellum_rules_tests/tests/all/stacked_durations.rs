//! Effects that last "for as long as this creature remains tapped" on identical tokens of a
//! six-player state, where alike tokens share one slot (see CR 611.2b).

use vellum_card::definition::Shape;
use vellum_card::effect::build::{modify, target};
use vellum_card::{
    Ability, CardDef, Cost, Duration, Face, Keywords, Modification, SourceBound, TargetSpec, Types,
};
use vellum_kernel::event::Sink;
use vellum_kernel::stacks::TokenMerge;

use super::LAND;
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, apply, continuous::layers,
};

static SOLDIER: CardDef = CardDef {
    name: "Test Soldier",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}: Target creature gains flying for as long as this artifact remains tapped."
static BANNER: CardDef = CardDef {
    name: "Test Banner",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::WhileSource(SourceBound::TAPPED),
            ))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &SOLDIER, &BANNER]);

const DECK: &Decklist = &[(52, "Test Land"), (4, "Test Soldier"), (4, "Test Banner")];

#[test]
fn untapping_one_source_ends_its_effect_on_the_token_it_named_alone() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let player = refresh_and_decide(&t, &mut s).player;
    let mut put = |def| put_token_stack_on_battlefield(&t, &mut s, player, def, 1);
    let soldiers = [put(&SOLDIER), put(&SOLDIER)];
    let banners = [put(&BANNER), put(&BANNER)];
    let mut x = Scratch::new();
    for (banner, soldier) in banners.into_iter().zip(soldiers) {
        let mut activated = false;
        loop {
            let d = refresh_and_decide(&t, &mut s);
            if activated && d.kind == DecisionKind::Priority && s.stack().is_empty() {
                break;
            }
            let options: Vec<_> = (0..d.len())
                .map(|i| d.candidates.option(Choice::at(i)))
                .collect();
            let wanted = |option: &Option<Opt<_>>| match *option {
                Some(Opt::Activate { slot, .. }) => !activated && slot == banner,
                Some(Opt::Object(slot)) => slot == soldier,
                _ => false,
            };
            let at = (options.iter().position(wanted))
                .or_else(|| options.iter().position(|&option| option == Some(Opt::Pass)))
                .unwrap_or_else(|| panic!("no banner, target or pass in {d:?}: {options:?}"));
            activated |= matches!(options[at], Some(Opt::Activate { .. }));
            apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
        }
    }
    layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    s.coalesce_tokens(|_, _| TokenMerge::AnyTimestamp);
    s.check_invariants(&t).unwrap();
    let flying = |s: &crate::facade::State<crate::facade::Large>| {
        soldiers.map(|slot| {
            s.battlefield().contains(&slot) && s.derived(slot).keywords.contains(Keywords::FLYING)
        })
    };
    assert_eq!(flying(&s), [true, true], "the two tokens stay apart");

    s.board().set_tapped(banners[0], false);
    refresh_and_decide(&t, &mut s);
    assert_eq!(flying(&s), [false, true]);
}

//! Craft with one object of each of several kinds, as "a Dinosaur, a Merfolk, a Pirate, and a
//! Vampire" is (see CR 702.167a), and what a permanent exiled as craft is activated triggers, with
//! test-only cards whose kinds are colors.

use vellum_card::definition::Shape;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of, object_index};
use crate::facade::card::Purpose;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Slot};

/// "Craft with a white creature, a blue creature, a black creature, and a red creature {0}."
static CRAFTER: CardDef = CardDef {
    name: "Test Crafter",
    shape: Shape::Transforming,
    faces: &[
        Face {
            types: Types::ARTIFACT,
            abilities: &[Ability::craft(Cost::of_parts(&CostPart::craft(
                Chosen::materials_of_each(&[
                    Filter::Colors(Colors::WHITE),
                    Filter::Colors(Colors::BLUE),
                    Filter::Colors(Colors::BLACK),
                    Filter::Colors(Colors::RED),
                ]),
            )))],
            has_mana_cost: true,
            ..Face::EMPTY
        },
        Face {
            name: "Test Crafted",
            types: Types::ARTIFACT,
            ..Face::EMPTY
        },
    ],
    tokens: &[],
};

const fn creature(colors: u8) -> [Face; 1] {
    [Face {
        types: Types::CREATURE,
        colors: Colors(colors),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }
    .cost(mana("{1}"))]
}

/// The creatures of colors: bit 0 is white, 1 blue, 2 black and 3 red.
static KINDS: [CardDef; 7] = [
    card("Test White", &creature(1)),
    card("Test Blue", &creature(2)),
    card("Test Black", &creature(4)),
    card("Test Red", &creature(8)),
    card("Test White-Blue", &creature(3)),
    card("Test Black-Red", &creature(12)),
    card("Test All", &creature(15)),
];

static TOKEN: CardDef = CardDef {
    name: "Test Token",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        colors: Colors(15),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{0}: Create two 1/1 tokens of four colors."
static MAKER: CardDef = CardDef {
    name: "Test Maker",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::NONE).effect(&create_tokens(you(), &TOKEN, 2))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&TOKEN],
};

/// "When this creature is exiled from the battlefield while you're activating a craft ability, you
/// gain 1 life."
static GNOME: CardDef = card(
    "Test Gnome",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(0),
        toughness: Some(3),
        abilities: &[Ability::triggered(&Trigger::EXILED_TO_CRAFT).effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }
    .cost(mana("{1}"))],
);

/// "Sacrifice an artifact: Add {C}{C}."
static OUTLET: CardDef = card(
    "Test Outlet",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))]),
            ManaSet::of(ManaColor::Colorless, 2),
        )],
        ..Face::EMPTY
    }
    .cost(mana("{1}"))],
);

/// "If a card or token would be put into a graveyard from anywhere, exile it instead."
static PEACE: CardDef = card(
    "Test Peace",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            Zone::Graveyard,
            Zone::Exile,
        ))],
        ..Face::EMPTY
    }
    .cost(mana("{1}"))],
);

/// "Craft with enchantment {2}."
static COSTLY: CardDef = CardDef {
    name: "Test Costly Crafter",
    shape: Shape::Transforming,
    faces: &[
        Face {
            types: Types::ENCHANTMENT,
            abilities: &[Ability::craft(Cost::of(
                mana("{2}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ENCHANTMENT),
                    Measure::Count(1),
                )),
            ))],
            has_mana_cost: true,
            ..Face::EMPTY
        },
        Face {
            name: "Test Costly Crafted",
            types: Types::ENCHANTMENT,
            ..Face::EMPTY
        },
    ],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &GNOME, &OUTLET, &PEACE, &COSTLY, &LAND, &CRAFTER, &MAKER, &KINDS[0], &KINDS[1], &KINDS[2],
    &KINDS[3], &KINDS[4], &KINDS[5], &KINDS[6],
]);
const DECK: &Decklist = &[
    (32, "Test Land"),
    (1, "Test Gnome"),
    (1, "Test Outlet"),
    (1, "Test Peace"),
    (1, "Test Costly Crafter"),
    (2, "Test Crafter"),
    (1, "Test Maker"),
    (3, "Test White"),
    (3, "Test Blue"),
    (3, "Test Black"),
    (3, "Test Red"),
    (3, "Test White-Blue"),
    (3, "Test Black-Red"),
    (3, "Test All"),
];

/// The answer that activates an ability of the permanent in `slot`, if one is offered.
fn offered(g: &mut Game, slot: Slot) -> Option<Choice> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .find(|opt| matches!(opt, Opt::Activate { slot: s, .. } if *s == slot))
        .and_then(|opt| index_of(&d, opt))
}

/// Whether a different object of `colors` can stand for each of the four kinds, by trying them
/// all.
fn fills(colors: &[u8], kind: u8) -> bool {
    kind == 4
        || (0..colors.len()).any(|i| {
            let mut rest = colors.to_vec();
            rest.remove(i) & (1 << kind) != 0 && fills(&rest, kind + 1)
        })
}

/// Craft is offered exactly where four different objects fill the four kinds, and whichever
/// of the offered objects are picked, in whatever order, they do.
#[test]
fn every_pick_leaves_an_object_for_each_kind() {
    let mut activated = 0;
    for seed in 0..60_usize {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let crafter = g.give(g.me, CRAFTER.name, Zone::Battlefield);
        // A small generator: which card each of three to six objects is, and where it lies.
        let mut state = seed * 7919 + 1;
        let mut next = |n: usize| {
            state = (state * 1_103_515_245 + 12_345) % (1 << 31);
            (state >> 8) % n
        };
        let mut objects: Vec<(Slot, u8)> = Vec::new();
        for _ in 0..3 + next(4) {
            let card = &KINDS[next(KINDS.len())];
            let zone = [Zone::Battlefield, Zone::Graveyard][next(2)];
            if objects
                .iter()
                .filter(|&&(_, c)| c == card.faces[0].colors.0)
                .count()
                < 3
            {
                objects.push((g.give(g.me, card.name, zone), card.faces[0].colors.0));
            }
        }
        let colors: Vec<u8> = objects.iter().map(|&(_, colors)| colors).collect();
        let activate = offered(&mut g, crafter);
        assert_eq!(activate.is_some(), fills(&colors, 0), "{colors:?}");
        let Some(activate) = activate else { continue };
        activated += 1;
        g.choose(activate);
        while g.current().prompt.purpose == Purpose::ExileCost {
            let d = g.current();
            g.choose(Choice(u16::try_from(next(d.len())).unwrap()));
        }
        assert_eq!(g.s.stack().len(), 1, "{colors:?}: craft is on the stack");
        let exiled: Vec<u8> = (objects.iter())
            .filter(|&&(slot, _)| g.s.object(slot).zone() == Zone::Exile)
            .map(|&(_, colors)| colors)
            .collect();
        assert_eq!(exiled.len(), 4, "{colors:?}");
        assert!(fills(&exiled, 0), "{exiled:?} of {colors:?}");
    }
    assert!(activated > 10, "only {activated} games crafted");
}

/// Two tokens that are alike are two objects, though the prompt offers one of them at a time (see
/// CR 111.1).
#[test]
fn two_tokens_that_are_alike_stand_for_two_kinds() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let crafter = g.give(g.me, CRAFTER.name, Zone::Battlefield);
    let white = g.give(g.me, "Test White", Zone::Graveyard);
    let maker = g.give(g.me, MAKER.name, Zone::Battlefield);
    g.give(g.me, "Test Blue", Zone::Battlefield);
    assert_eq!(offered(&mut g, crafter), None);
    let make = offered(&mut g, maker).expect("the token ability");
    g.choose(make);
    g.pass_both();
    let craft = offered(&mut g, crafter).expect("two tokens fill two kinds");
    g.choose(craft);
    let d = g.current();
    g.choose(object_index(&d, white).expect("the white card is offered"));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    let tokens = (g.s.battlefield().iter()).filter(|&&slot| g.s.object(slot).is_token());
    assert_eq!(tokens.count(), 0, "both tokens were exiled");
    assert_eq!(g.s.object(white).zone(), Zone::Exile);
}

/// Market Gnome's ruling: "in some uncommon cases, the ability will also trigger if Market Gnome is
/// exiled while you're activating mana abilities as part of paying for that craft ability", as
/// when what a mana ability sacrifices is exiled instead. One that dies is not
/// exiled, so it does not trigger.
#[test]
fn a_mana_ability_that_pays_for_craft_exiles_to_craft() {
    for (peace, gained) in [(true, 1), (false, 0)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let crafter = g.give(g.me, COSTLY.name, Zone::Battlefield);
        let gnome = g.give(g.me, GNOME.name, Zone::Battlefield);
        g.give(g.me, OUTLET.name, Zone::Battlefield);
        if peace {
            g.give(g.me, PEACE.name, Zone::Battlefield);
        }
        let life = i64::from(g.s.player(g.me).life());
        let craft = offered(&mut g, crafter).expect("the Gnome makes the mana");
        g.choose(craft);
        while g.current().kind != DecisionKind::Priority {
            g.choose(Choice(0));
        }
        let to = if peace { Zone::Exile } else { Zone::Graveyard };
        assert_eq!(g.s.object(gnome).zone(), to);
        g.pass_both();
        assert_eq!(i64::from(g.s.player(g.me).life()) - life, gained);
    }
}

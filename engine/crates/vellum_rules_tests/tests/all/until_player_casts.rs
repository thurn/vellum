//! An effect that lasts "until a player casts a creature spell" ([`Duration::UntilPlayerCasts`])
//! ends for a spell of any player as it becomes cast, whatever becomes of the spell (CR 601.2i,
//! CR 611.2a). Neither oracle plays this for an opponent's spell, so no card's scenario holds it.

use vellum_card::effect::build::modify;
use vellum_card::{
    Ability, CardDef, Duration, Face, Filter, Keywords, ManaCost, Modification, Subtype, Subtypes,
    TargetSpec, Types,
};

use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

static SCULPT: CardDef = vellum_card::card(
    "Test Sculpt",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
            .effect(&modify(
                vellum_card::effect::build::target(),
                &[
                    Modification::SetTypes(Types::ENCHANTMENT),
                    Modification::LoseAllAbilities,
                ],
                Duration::UntilPlayerCasts(&Filter::Types(Types::CREATURE)),
            ))])],
);
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Bear]))
        .power_toughness(2, 2)],
);
static TRICK: CardDef = vellum_card::card(
    "Test Trick",
    &[Face::EMPTY.cost(ManaCost::NONE).types(Types::INSTANT)],
);
static AMBUSH: CardDef = vellum_card::card(
    "Test Ambush",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::FLASH)],
);

static CARDS: CardTable = CardTable::new(&[&SCULPT, &BEAR, &TRICK, &AMBUSH]);
const DECK: &Decklist = &[
    (15, "Test Sculpt"),
    (15, "Test Bear"),
    (15, "Test Trick"),
    (15, "Test Ambush"),
];

fn cast(g: &mut Game, card: Slot) {
    loop {
        let d = g.decide();
        let offered = (0..d.len() as u16)
            .filter_map(|i| d.candidates.option(Choice(i)))
            .find(|o| matches!(o, Opt::Cast { slot, .. } if *slot == card));
        if let Some(cast) = offered {
            return g.pick(cast);
        }
        assert_eq!(g.s.turn().number(), 1, "the spell is offered");
        g.choose(Choice(0));
    }
}

#[test]
fn an_opponents_creature_spell_ends_it_while_on_the_stack() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let sculpt = g.give(g.me, SCULPT.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let trick = g.give(g.them, TRICK.name, Zone::Hand);
    let ambush = g.give(g.them, AMBUSH.name, Zone::Hand);
    cast(&mut g, sculpt);
    g.pass_both();
    g.current();
    assert_eq!(g.s.types(&g.t, bear), Types::ENCHANTMENT);
    assert!(!g.s.has_subtype(&g.t, bear, Subtype::Bear));

    cast(&mut g, trick);
    g.current();
    assert_eq!(g.s.types(&g.t, bear), Types::ENCHANTMENT);

    cast(&mut g, ambush);
    g.current();
    assert_eq!(g.s.object(ambush).zone(), Zone::Stack);
    assert_eq!(g.s.types(&g.t, bear), Types::CREATURE);
    assert!(g.s.has_subtype(&g.t, bear, Subtype::Bear));
}

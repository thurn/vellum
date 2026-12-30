//! Tapping lands another player controls for mana that only casts spells
//! ([`Governed::TapOthersLandsForMana`]): when a player is stopped for it, what the mana may be
//! spent on, and who chooses the mana that "its controller adds" (CR 106.6, CR 106.12a).

use vellum_card::effect::build::change_rule;
use vellum_card::{
    Ability, Added, AlsoPays, CardDef, Duration, Face, Filter, Governed, ManaChange, ManaColor,
    ManaCost, ManaRestriction, ManaSet, Players, RuleChange, Subtype, Subtypes, Tapped, TargetSpec,
    Types, When, ZoneSet,
};

use super::cast::Game;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, PlayerSet, Profile};

static RAID: CardDef = vellum_card::card(
    "Test Raid",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::TapOthersLandsForMana,
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])],
);
static FOREST: CardDef = vellum_card::card(
    "Test Forest",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Forest]))],
);
static CREATURES: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::CREATURE),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOf(&Filter::Types(Types::CREATURE)),
    rider: None,
};
/// "{T}: Add {R}. Spend this mana only to cast a creature spell or activate an ability of a
/// creature."
static DEN: CardDef = vellum_card::card(
    "Test Den",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&CREATURES)])],
);
static AURA: CardDef = vellum_card::card(
    "Test Fertile Aura",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
            Ability::mana_change(&ManaChange::adds(Tapped::AttachedTo, Added::AnyColor(1))),
        ])],
);
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY
        .cost(ManaCost::new(0, [0, 0, 0, 0, 1, 0]))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static TRICK: CardDef = vellum_card::card(
    "Test Trick",
    &[Face::EMPTY
        .cost(ManaCost::new(0, [0, 0, 0, 0, 1, 0]))
        .types(Types::INSTANT)],
);

static CARDS: CardTable = CardTable::new(&[&RAID, &FOREST, &DEN, &AURA, &BEAR, &TRICK]);
const DECK: &Decklist = &[
    (12, "Test Raid"),
    (12, "Test Forest"),
    (12, "Test Den"),
    (12, "Test Fertile Aura"),
    (12, "Test Bear"),
    (12, "Test Trick"),
];

/// A game whose first player makes mana at priority, as a person does.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let taps_mana = PlayerSet::only(g.me);
    g.s.set_profile(Profile {
        taps_mana,
        ..Profile::EXACT
    });
    g
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

fn options(d: &Decision) -> Vec<Opt> {
    (0..d.len() as u16)
        .filter_map(|i| d.candidates.option(Choice(i)))
        .collect()
}

fn cast(g: &mut Game, card: Slot) {
    let d = g.decide();
    let cast = options(&d)
        .into_iter()
        .find(|o| matches!(o, Opt::Cast { slot, .. } if *slot == card))
        .expect("the spell is offered");
    g.pick(cast);
}

fn mana(g: &Game, seat: Seat, color: ManaColor) -> u8 {
    g.s.player(seat).mana().amounts()[color.index()]
}

/// Priority passes by itself where the lands could only make mana that nothing spends, and stops
/// where the player has a spell that they lack nothing but the mana for.
#[test]
fn a_spell_that_lacks_only_mana_stops_the_priority() {
    let mut g = game();
    let raid = g.give(g.me, RAID.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Hand);
    let land = g.give(g.them, FOREST.name, Zone::Battlefield);
    refresh(&mut g);
    cast(&mut g, raid);
    let d = g.decide();
    let green = Opt::Mana {
        slot: land,
        color: ManaColor::Green,
    };
    assert_eq!(d.player, g.me);
    assert_eq!(options(&d), [Opt::Pass, green]);
    g.pick(green);
    assert_eq!(
        mana(&g, g.me, ManaColor::Green),
        0,
        "it remembers its restriction"
    );
    assert!(g.offers_cast(bear));

    let mut g = game();
    let raid = g.give(g.me, RAID.name, Zone::Hand);
    g.give(g.them, FOREST.name, Zone::Battlefield);
    refresh(&mut g);
    cast(&mut g, raid);
    let d = g.decide();
    assert!(
        !options(&d).iter().any(|o| matches!(o, Opt::Mana { .. })),
        "{d:?}"
    );
}

/// The land's own restriction and "only to cast spells" both hold.
#[test]
fn a_restriction_of_the_land_is_narrowed_to_spells() {
    let mut g = game();
    let raid = g.give(g.me, RAID.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Hand);
    let den = g.give(g.them, DEN.name, Zone::Battlefield);
    refresh(&mut g);
    cast(&mut g, raid);
    let d = g.decide();
    let tap = options(&d)
        .into_iter()
        .find(|o| matches!(o, Opt::Activate { slot, .. } if *slot == den))
        .expect("the land's ability is offered");
    g.pick(tap);
    let held = g.s.player(g.me).remembered_mana();
    let [unit] = held else {
        panic!("one mana that remembers: {held:?}");
    };
    let restriction = g.t.restriction(unit.restriction);
    assert_eq!(unit.color, ManaColor::Red);
    assert_eq!(restriction.also, AlsoPays::Nothing);
    assert_eq!(restriction.cast, CREATURES.cast);
}

/// "Its controller adds an additional one mana of any color" asks the player whose land it is.
#[test]
fn the_controller_of_the_land_chooses_what_an_aura_adds() {
    let mut g = game();
    let raid = g.give(g.me, RAID.name, Zone::Hand);
    let aura = g.give(g.me, AURA.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Hand);
    let land = g.give(g.them, FOREST.name, Zone::Battlefield);
    refresh(&mut g);
    cast(&mut g, aura);
    cast(&mut g, raid);
    g.decide();
    g.pick(Opt::Mana {
        slot: land,
        color: ManaColor::Green,
    });
    let d = g.decide();
    assert_eq!((d.player, d.len()), (g.them, 5));
    assert_ne!(d.kind, DecisionKind::Priority);
    g.choose(Choice(ManaColor::Blue.index() as u16));
    assert_eq!(mana(&g, g.them, ManaColor::Blue), 1);
    assert_eq!(mana(&g, g.them, ManaColor::Green), 0);
    assert_eq!(g.s.player(g.me).remembered_mana().len(), 1);
}

/// The lands are offered for an instant until the turn ends, and never in the next turn.
#[test]
fn the_permission_ends_with_the_turn() {
    let mut g = game();
    let raid = g.give(g.me, RAID.name, Zone::Hand);
    g.give(g.me, TRICK.name, Zone::Hand);
    g.give(g.them, FOREST.name, Zone::Battlefield);
    refresh(&mut g);
    cast(&mut g, raid);
    let mut offers = [0; 2];
    loop {
        let d = g.decide();
        let turn = usize::from(g.s.turn().number());
        if turn > 2 {
            break;
        }
        let offered = options(&d)
            .iter()
            .any(|o| matches!(o, Opt::Mana { .. }) && d.player == g.me);
        offers[turn - 1] += usize::from(offered);
        g.choose(Choice(0));
    }
    assert!(offers[0] > 0);
    assert_eq!(offers[1], 0);
}

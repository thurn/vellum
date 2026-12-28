//! An additional amount of mana counted from the game ([`Added::Counted`]) for a land that is tapped
//! for mana, with test-only cards.

use vellum_card::effect::build::permanents;
use vellum_card::{
    Added, Amount, Cost, CostPart, Filter, ManaChange, ManaColor, ManaSet, Subtype, SubtypeWords,
    Subtypes, Tapped, TargetSpec, mana,
};

use crate::cast::{Game, ISLAND, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Payment, PlayerSet, Profile};

/// "Enchant land. Whenever enchanted land is tapped for mana, its controller adds an additional {G}
/// for each Elf on the battlefield."
static GUIDANCE: CardDef = vellum_card::card(
    "Test Guidance",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        abilities: &[
            Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
            Ability::mana_change(&ManaChange::adds(
                Tapped::AttachedTo,
                Added::Counted(
                    ManaColor::Green,
                    &Amount::Count(&permanents(Filter::Subtype(Subtype::Elf))),
                ),
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const ELF_FACE: Face = Face {
    types: Types::CREATURE,
    subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Elf])),
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
};

static ELF: CardDef = vellum_card::card("Test Elf", &[ELF_FACE]);

/// An Elf with "Sacrifice this creature: Add {B}."
static PET: CardDef = vellum_card::card(
    "Test Elf Pet",
    &[Face {
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Black),
        )],
        ..ELF_FACE
    }],
);

/// A land that makes {U} by its land type alone, with no printed ability.
static LAKE: CardDef = vellum_card::card(
    "Test Lake",
    &[Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Island])),
        ..Face::EMPTY
    }],
);

/// "{1}, {T}: Add {W}."
static SPRING: CardDef = vellum_card::card(
    "Test Spring",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::one(ManaColor::White),
        )],
        ..Face::EMPTY
    }],
);

const fn sorcery(cost: vellum_card::ManaCost) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static BLUE: CardDef = vellum_card::card("Test Blue", &[sorcery(mana("{U}"))]);
static TWO: CardDef = vellum_card::card("Test Two", &[sorcery(mana("{2}"))]);
static TWO_ELVES: CardDef = vellum_card::card("Test Two Elves", &[sorcery(mana("{U}{G}{G}"))]);
static THREE_ELVES: CardDef =
    vellum_card::card("Test Three Elves", &[sorcery(mana("{U}{G}{G}{G}"))]);
static FIVE: CardDef = vellum_card::card("Test Five", &[sorcery(mana("{U}{G}{G}{B}{B}"))]);
static SIX: CardDef = vellum_card::card("Test Six", &[sorcery(mana("{6}"))]);
static WHITE_GREEN: CardDef = vellum_card::card("Test White", &[sorcery(mana("{W}{G}"))]);
static WHITE_GREENS: CardDef = vellum_card::card("Test Whiter", &[sorcery(mana("{W}{G}{G}"))]);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND,
    &GUIDANCE,
    &ELF,
    &PET,
    &LAKE,
    &SPRING,
    &BLUE,
    &TWO,
    &TWO_ELVES,
    &THREE_ELVES,
    &FIVE,
    &SIX,
    &WHITE_GREEN,
    &WHITE_GREENS,
]);

fn game() -> Game {
    let deck = &[
        (24, ISLAND.name),
        (2, GUIDANCE.name),
        (4, ELF.name),
        (4, PET.name),
        (2, LAKE.name),
        (2, SPRING.name),
        (1, BLUE.name),
        (1, TWO.name),
        (1, TWO_ELVES.name),
        (1, THREE_ELVES.name),
        (1, FIVE.name),
        (1, SIX.name),
        (1, WHITE_GREEN.name),
        (1, WHITE_GREENS.name),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

/// Your `land`, enchanted with an Aura of `player`'s.
fn enchanted(g: &mut Game, land: &CardDef, player: crate::facade::ids::Seat) -> Slot {
    let land = g.give(g.me, land.name, Zone::Battlefield);
    let aura = g.give(player, GUIDANCE.name, Zone::Battlefield);
    g.s.board().attach(aura, land);
    land
}

fn casts_with_nothing_left(g: &mut Game, spell: Slot) {
    let me = g.me;
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.player(me).mana().amounts(), [0; 6]);
}

/// An Elf of each player makes {G}{G} beside the land's own {U}, and never a third. The land's
/// controller adds it, also when an opponent controls the Aura.
#[test]
fn every_players_elves_are_counted_for_the_lands_controller() {
    for aura_is_yours in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        enchanted(&mut g, &LAKE, if aura_is_yours { me } else { them });
        g.give(me, ELF.name, Zone::Battlefield);
        g.give(them, ELF.name, Zone::Battlefield);
        let two = g.give(me, TWO_ELVES.name, Zone::Hand);
        let three = g.give(me, THREE_ELVES.name, Zone::Hand);
        assert!(!g.offers_cast(three));
        casts_with_nothing_left(&mut g, two);
    }
}

/// With no Elf on the battlefield the land makes only its own mana.
#[test]
fn no_elf_adds_nothing() {
    let mut g = game();
    let me = g.me;
    enchanted(&mut g, &LAKE, me);
    let two = g.give(me, TWO.name, Zone::Hand);
    let blue = g.give(me, BLUE.name, Zone::Hand);
    assert!(!g.offers_cast(two));
    casts_with_nothing_left(&mut g, blue);
}

/// Two Elves that sacrifice themselves for {B} are counted if the land is tapped first, so the three
/// permanents make five mana together, and never six.
#[test]
fn the_land_is_tapped_before_the_elves_it_counts_are_sacrificed() {
    for payment in [Payment::KeepMostPayable, Payment::Manual] {
        for last in [false, true] {
            let mut g = game();
            let me = g.me;
            enchanted(&mut g, &LAKE, me);
            g.give(me, PET.name, Zone::Battlefield);
            g.give(me, PET.name, Zone::Battlefield);
            let five = g.give(me, FIVE.name, Zone::Hand);
            let six = g.give(me, SIX.name, Zone::Hand);
            g.s.set_profile(Profile {
                payment,
                full_control: PlayerSet::only(me),
                ..g.s.profile()
            });
            assert!(!g.offers_cast(six));
            assert!(g.offers_cast(five));
            g.pick(cast(five));
            for _ in 0..12 {
                let d = g.current();
                if d.kind == DecisionKind::Priority {
                    break;
                }
                g.choose(Choice(if last { d.len() - 1 } else { 0 } as u16));
            }
            assert_eq!(g.current().kind, DecisionKind::Priority);
            assert_eq!(g.s.object(five).zone(), Zone::Stack);
            assert_eq!(g.s.player(me).mana().amounts(), [0; 6]);
        }
    }
}

/// The price of the land's own ability can only be paid by sacrificing one of the two Elves, so the
/// land then adds {G} for the one that is left.
#[test]
fn an_elf_sacrificed_for_the_lands_price_is_not_counted() {
    let mut g = game();
    let me = g.me;
    enchanted(&mut g, &SPRING, me);
    g.give(me, PET.name, Zone::Battlefield);
    g.give(me, ELF.name, Zone::Battlefield);
    let one = g.give(me, WHITE_GREEN.name, Zone::Hand);
    let two = g.give(me, WHITE_GREENS.name, Zone::Hand);
    assert!(!g.offers_cast(two));
    casts_with_nothing_left(&mut g, one);
}

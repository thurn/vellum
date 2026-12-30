//! "Bands with other" that an effect grants or takes away, and a prevention of damage to a band,
//! with test-only cards: a land that gives green legendary creatures "bands with other legendary
//! creatures", effects that remove the ability or banding, and a creature that protects its band
//! from Deserts (see CR 702.22b, see CR 702.22c, see CR 702.22e, see CR 702.22f).

use vellum_card::effect::build::{modify, permanents, target};
use vellum_card::{
    Colors, Condition, DamageMatch, Filter, LayerSpec, Modification, Recipients, Replacement,
    SpecIx, SubtypeWords, Supertypes, TargetSpec,
};
use vellum_kernel::format::Format;

use super::super::effects::resolve;
use super::{DecisionKind, Game, Opt, Slot, options};
use crate::facade::card::{
    Ability, CardDef, Face, Keywords, Objects, Players, Subtype, Subtypes, Types,
};
use crate::facade::continuous;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Target, Zone};
use crate::facade::{CardTable, Decklist, GameTable};

const fn creature(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const fn legend(colors: Colors) -> Face {
    Face {
        colors,
        supertypes: Supertypes::LEGENDARY,
        ..creature(2, 2)
    }
}

const fn card(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}

static LEGENDS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Supertypes(Supertypes::LEGENDARY),
]);

/// "Green legendary creatures you control have 'bands with other legendary creatures.'"
static HOUSE: CardDef = card(
    "Test House",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Colors(Colors::GREEN),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })],
        grants: &[Ability::bands_with_other(&LEGENDS)],
        ..Face::EMPTY
    }],
);
static GREEN: CardDef = card("Test Green Legend", &[legend(Colors::GREEN)]);
static VERDANT: CardDef = card("Test Verdant Legend", &[legend(Colors::GREEN)]);
static RED: CardDef = card("Test Red Legend", &[legend(Colors::RED)]);
static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);
static GIANT: CardDef = card("Test Giant", &[creature(4, 4)]);
/// A 2/2 with banding and a printed "bands with other legendary creatures".
static BOTH: CardDef = card(
    "Test Both",
    &[Face {
        keywords: Keywords::BANDING,
        supertypes: Supertypes::LEGENDARY,
        abilities: &[Ability::bands_with_other(&LEGENDS)],
        ..creature(2, 2)
    }],
);
/// "As long as this creature is attacking, prevent all damage Deserts would deal to this creature
/// and to creatures banded with this creature."
static CAMEL: CardDef = card(
    "Test Camel",
    &[Face {
        keywords: Keywords::BANDING,
        abilities: &[
            Ability::replacing(&Replacement::prevents_damage_matching(&DamageMatch {
                source: Filter::Subtype(Subtype::Desert),
                to: Some(Recipients::Permanents(permanents(Filter::BandedWithThis))),
                combat: None,
            }))
            .only_if(&Condition::Is(Objects::This, Filter::Attacking)),
        ],
        ..creature(0, 1)
    }],
);
/// A Desert that is a 4/4 creature.
static DESERT: CardDef = card(
    "Test Desert",
    &[Face {
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Desert])),
        ..creature(4, 4)
    }],
);

static CREATURE: TargetSpec = TargetSpec::permanent(Filter::Types(Types::CREATURE));

/// "Target creature loses all 'bands with other' abilities until end of turn."
static NO_BANDS_WITH: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::LoseBandsWithOther],
    vellum_card::Duration::EndOfTurn,
));
/// "Target creature loses banding until end of turn."
static NO_BANDING: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::LoseKeywords(Keywords::BANDING)],
    vellum_card::Duration::EndOfTurn,
));
/// "Target creature can't have or gain banding until end of turn."
static NEVER_BANDING: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::CantHaveKeywords(Keywords::BANDING)],
    vellum_card::Duration::EndOfTurn,
));

/// Holds the effects, so that the game knows each one's mechanics.
static SPELLS: CardDef = card(
    "Test Spells",
    &[Face {
        types: Types::SORCERY,
        abilities: &[NO_BANDS_WITH, NO_BANDING, NEVER_BANDING],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &HOUSE, &GREEN, &VERDANT, &RED, &BEAR, &GIANT, &BOTH, &CAMEL, &DESERT, &SPELLS,
]);

const DECK: &Decklist = &[
    (4, "Test House"),
    (4, "Test Green Legend"),
    (4, "Test Verdant Legend"),
    (4, "Test Red Legend"),
    (4, "Test Bear"),
    (4, "Test Giant"),
    (4, "Test Both"),
    (4, "Test Camel"),
    (4, "Test Desert"),
    (4, "Test Spells"),
];

fn game() -> Game {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    Game::with_table(t, 1)
}

fn refresh(g: &mut Game) {
    continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
}

/// `ability` of the attacking player's resolves, aimed at `at`.
fn resolves(g: &mut Game, ability: &'static Ability, at: Slot) {
    let spells = g.cards(g.attacker, "Test Spells")[0];
    let spells = g.s.object_ref(spells);
    let targets = [Target::object(SpecIx::new(0), g.s.object_ref(at))];
    assert!(resolve(&g.t, &mut g.s, &mut g.x, spells, ability, &targets, &[]).is_none());
    refresh(g);
}

fn attacks(slot: Slot, band: Slot) -> Opt {
    Opt::Attack {
        slot,
        band: Some(band),
    }
}

/// Whether the attacking player is offered to put `slot` in the band of `first`, itself for a new
/// band.
fn offered(g: &mut Game, slot: Slot, first: Slot) -> bool {
    options(&g.expect(DecisionKind::Attacker)).contains(&attacks(slot, first))
}

/// How many "bands with other" abilities the permanent in `slot` has.
fn bands_with(g: &Game, slot: Slot) -> usize {
    (g.s.abilities(&g.t, slot))
        .filter(|(_, ability)| ability.bands_with().is_some())
        .count()
}

fn done_if_asked(g: &mut Game, kind: DecisionKind) {
    if g.decide().kind == kind {
        g.pick(kind, Opt::Done);
    }
}

/// Declares `band` as one band and nothing else, and the defending player blocks with `blocker`.
fn band_blocked_by(g: &mut Game, band: &[Slot], blocker: Slot) {
    g.pass_to_combat();
    for &slot in band {
        g.pick(DecisionKind::Attacker, attacks(slot, band[0]));
    }
    done_if_asked(g, DecisionKind::Attacker);
    g.pick(DecisionKind::Blocker, Opt::Block(blocker));
    if g.decide().kind == DecisionKind::BlockTarget {
        g.pick_object(DecisionKind::BlockTarget, band[0]);
    }
    done_if_asked(g, DecisionKind::Blocker);
}

/// Divides the blocker's 4 damage evenly between the two creatures it blocks, which is lethal to
/// each, and plays combat out.
fn divide_evenly(g: &mut Game) {
    g.pick(DecisionKind::DamageDivision, Opt::Number(2));
    g.finish_combat();
}

/// The quality is "legendary creatures" of any color, so one green legend leads another legend of
/// either color. The red legend has no ability of its own and starts no band.
#[test]
fn a_granted_ability_lets_a_green_legend_lead_any_legend() {
    for other in ["Test Verdant Legend", "Test Red Legend"] {
        let mut g = game();
        let a = g.attacker;
        g.put(a, "Test House");
        let green = g.put(a, "Test Green Legend");
        let other_legend = g.put(a, other);
        refresh(&mut g);
        assert_eq!(bands_with(&g, green), 1);
        g.pass_to_combat();
        assert_eq!(
            offered(&mut g, other_legend, other_legend),
            other == "Test Verdant Legend"
        );
        g.pick(DecisionKind::Attacker, attacks(green, green));
        g.pick(DecisionKind::Attacker, attacks(other_legend, green));
        assert_eq!(g.s.combat_band(other_legend), Some(green));
    }
}

/// Each member must be legendary, and the ability counts only for its controller's creatures.
#[test]
fn a_nonlegendary_creature_does_not_join_and_an_opponents_legend_gets_nothing() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    g.put(a, "Test House");
    let green = g.put(a, "Test Green Legend");
    let bear = g.put(a, "Test Bear");
    let theirs = g.put(d, "Test Green Legend");
    refresh(&mut g);
    assert_eq!(bands_with(&g, theirs), 0);
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, attacks(green, green));
    assert!(!offered(&mut g, bear, green));
    assert!(!offered(&mut g, bear, bear));
}

/// Under CR 702.22k the active player divides the blocker's damage while the ability is there.
/// The band outlasts it (see CR 702.22e): with the land gone, one block still blocks both, and the
/// defending player divides the damage.
#[test]
fn the_ability_moves_the_division_and_the_band_outlasts_the_land() {
    for leaves in [false, true] {
        let mut g = game();
        let (a, d) = (g.attacker, g.defender());
        let house = g.put(a, "Test House");
        let green = g.put(a, "Test Green Legend");
        let red = g.put(a, "Test Red Legend");
        let giant = g.put(d, "Test Giant");
        refresh(&mut g);
        band_blocked_by(&mut g, &[green, red], giant);
        if leaves {
            g.s.move_object(
                &mut Sink::off(),
                house,
                Zone::Graveyard,
                crate::facade::zone::Place::Top,
            )
            .unwrap();
            refresh(&mut g);
        }
        assert_eq!(g.s.combat_band(red), Some(green));
        let division = g.expect(DecisionKind::DamageDivision);
        assert_eq!(division.player, if leaves { d } else { a });
        divide_evenly(&mut g);
        assert_eq!(g.life(d), 20);
    }
}

/// Under CR 702.22j the defending player divides an attacker's damage between two legends that
/// block it, one of which has the ability, and not between a legend and another creature.
#[test]
fn the_defending_player_divides_damage_between_two_blocking_legends() {
    for (other, divides) in [("Test Red Legend", true), ("Test Bear", false)] {
        let mut g = game();
        let (a, d) = (g.attacker, g.defender());
        g.put(d, "Test House");
        let giant = g.put(a, "Test Giant");
        let blockers = [g.put(d, "Test Green Legend"), g.put(d, other)];
        refresh(&mut g);
        g.pass_to_combat();
        g.pick(DecisionKind::Attacker, Opt::attack(giant));
        done_if_asked(&mut g, DecisionKind::Attacker);
        for blocker in blockers {
            g.pick(DecisionKind::Blocker, Opt::Block(blocker));
        }
        done_if_asked(&mut g, DecisionKind::Blocker);
        let division = g.expect(DecisionKind::DamageDivision);
        assert_eq!(division.player, if divides { d } else { a });
    }
}

/// "Loses all 'bands with other' abilities" takes the printed and the granted one and leaves
/// banding. Losing banding, or being unable to have it, takes them too (see CR 702.22b).
#[test]
fn losing_bands_with_other_leaves_banding_and_losing_banding_takes_both() {
    for (effect, banding) in [
        (&NO_BANDS_WITH, true),
        (&NO_BANDING, false),
        (&NEVER_BANDING, false),
    ] {
        let mut g = game();
        let a = g.attacker;
        g.put(a, "Test House");
        let both = g.put(a, "Test Both");
        let green = g.put(a, "Test Green Legend");
        refresh(&mut g);
        assert_eq!((bands_with(&g, both), bands_with(&g, green)), (1, 1));
        resolves(&mut g, effect, both);
        resolves(&mut g, effect, green);
        assert_eq!((bands_with(&g, both), bands_with(&g, green)), (0, 0));
        assert_eq!(
            g.s.derived(both).keywords.contains(Keywords::BANDING),
            banding
        );
        g.pass_to_combat();
        assert!(!offered(&mut g, green, green));
        assert_eq!(offered(&mut g, both, both), banding);
    }
}

/// A grant with a later timestamp gives the ability back (see CR 613.7), except to a creature that
/// can't have banding.
#[test]
fn a_later_grant_gives_the_ability_back() {
    for (effect, after) in [(&NO_BANDS_WITH, 1), (&NO_BANDING, 1), (&NEVER_BANDING, 0)] {
        let mut g = game();
        let a = g.attacker;
        g.put(a, "Test House");
        let green = g.put(a, "Test Green Legend");
        refresh(&mut g);
        resolves(&mut g, effect, green);
        assert_eq!(bands_with(&g, green), 0);
        g.put(a, "Test House");
        refresh(&mut g);
        assert_eq!(bands_with(&g, green), after);
    }
}

/// The Camel and a creature without banding attack in a band, and an animated Desert that blocks
/// deals no damage to either. Another creature's damage is dealt.
#[test]
fn a_camel_protects_its_whole_band_from_deserts() {
    for (blocker, survives) in [("Test Desert", true), ("Test Giant", false)] {
        let mut g = game();
        let (a, d) = (g.attacker, g.defender());
        let camel = g.put(a, "Test Camel");
        let bear = g.put(a, "Test Bear");
        let blocker = g.put(d, blocker);
        refresh(&mut g);
        band_blocked_by(&mut g, &[camel, bear], blocker);
        divide_evenly(&mut g);
        assert_eq!(g.on_battlefield(camel), survives);
        assert_eq!(g.on_battlefield(bear), survives);
        if survives {
            assert_eq!(g.s.object(bear).damage(), 0);
        }
    }
}

/// The band is read as the damage would be dealt: a Camel that lost banding after the declaration
/// still protects it.
#[test]
fn a_camel_that_lost_banding_still_protects_its_band() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let camel = g.put(a, "Test Camel");
    let bear = g.put(a, "Test Bear");
    let desert = g.put(d, "Test Desert");
    refresh(&mut g);
    band_blocked_by(&mut g, &[camel, bear], desert);
    resolves(&mut g, &NO_BANDING, camel);
    divide_evenly(&mut g);
    assert!(g.on_battlefield(camel) && g.on_battlefield(bear));
}

/// Without a band only the Camel is protected, and only while it attacks.
#[test]
fn a_camel_protects_no_creature_outside_its_band_and_nothing_as_it_blocks() {
    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let camel = g.put(a, "Test Camel");
    let bear = g.put(a, "Test Bear");
    let deserts = [g.put(d, "Test Desert"), g.put(d, "Test Desert")];
    refresh(&mut g);
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(camel));
    g.pick(DecisionKind::Attacker, Opt::attack(bear));
    done_if_asked(&mut g, DecisionKind::Attacker);
    for (blocker, attacker) in deserts.into_iter().zip([camel, bear]) {
        g.pick(DecisionKind::Blocker, Opt::Block(blocker));
        g.pick_object(DecisionKind::BlockTarget, attacker);
    }
    done_if_asked(&mut g, DecisionKind::Blocker);
    g.finish_combat();
    assert!(g.on_battlefield(camel) && !g.on_battlefield(bear));

    let mut g = game();
    let (a, d) = (g.attacker, g.defender());
    let desert = g.put(a, "Test Desert");
    let camel = g.put(d, "Test Camel");
    refresh(&mut g);
    g.pass_to_combat();
    g.pick(DecisionKind::Attacker, Opt::attack(desert));
    done_if_asked(&mut g, DecisionKind::Attacker);
    g.pick(DecisionKind::Blocker, Opt::Block(camel));
    done_if_asked(&mut g, DecisionKind::Blocker);
    g.finish_combat();
    assert!(!g.on_battlefield(camel));
}

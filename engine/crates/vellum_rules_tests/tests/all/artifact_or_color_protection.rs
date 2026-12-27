//! "Protection from artifacts or from the color of your choice"
//! (`Protection::ArtifactOrChosenColor`), chosen as the effect begins.

use vellum_card::ObjectAbility;
use vellum_card::effect::build::{modify, target};
use vellum_card::prelude::{
    Ability, Amount, CardDef, Colors, Cost, Duration, Effect, Face, Filter, Modification,
    Protection, Recipients, TargetSpec, Types, card, mana,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// The answer after the five colors.
const ARTIFACTS: u8 = 5;
const RED: u8 = 3;

/// {0}: "Target creature gains protection from artifacts or from the color of your choice until
/// end of turn."
static BLESSING: CardDef = card(
    "Test Blessing",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddProtection(
                    Protection::ArtifactOrChosenColor,
                )],
                Duration::EndOfTurn,
            ))])],
);

const PINGER: Face = Face::EMPTY
    .types(Types::CREATURE)
    .power_toughness(1, 4)
    .abilities(&[Ability::activated(Cost::NONE)
        .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })]);

static GOLEM: CardDef = card(
    "Test Golem",
    &[Face {
        types: Types::CREATURE.union(Types::ARTIFACT),
        ..PINGER
    }],
);
static RUDDY: CardDef = card(
    "Test Ruddy",
    &[Face {
        colors: Colors::RED,
        ..PINGER
    }],
);

static CARDS: CardTable = CardTable::new(&[&BLESSING, &GOLEM, &RUDDY, &LAND]);
const DECK: &Decklist = &[
    (4, BLESSING.name),
    (4, GOLEM.name),
    (4, RUDDY.name),
    (20, LAND.name),
];

/// A creature given protection with the answer `chosen`, and an artifact and a red creature.
fn blessed(chosen: u8) -> (Game, Slot, [Slot; 2]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let safe = g.give(g.me, RUDDY.name, Zone::Battlefield);
    let sources = [GOLEM.name, RUDDY.name].map(|name| g.give(g.them, name, Zone::Battlefield));
    let spell = g.give(g.me, BLESSING.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(safe);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::ArtifactOrColor);
    assert_eq!(d.len(), 6);
    assert_eq!(
        d.candidates.option(Choice(5)),
        Some(Opt::Number(ARTIFACTS)),
        "artifacts come after the colors"
    );
    g.pick(Opt::Number(chosen));
    (g, safe, sources)
}

/// Whether the ability of `source` may target `at`.
fn may_target(g: &mut Game, source: Slot, at: Slot) -> bool {
    let controller = g.s.controller(source);
    while g.current().player != controller {
        g.pick(Opt::Pass);
    }
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    (0..d.len()).any(|i| d.candidates.object(Choice(i as u16)) == Some(at))
}

#[test]
fn artifacts_stop_artifact_sources_alone() {
    let (mut g, safe, [golem, _]) = blessed(ARTIFACTS);
    assert!(!may_target(&mut g, golem, safe));
    let (mut g, safe, [_, ruddy]) = blessed(ARTIFACTS);
    assert!(may_target(&mut g, ruddy, safe));
}

#[test]
fn a_color_stops_sources_of_that_color_alone() {
    let (mut g, safe, [_, ruddy]) = blessed(RED);
    assert!(!may_target(&mut g, ruddy, safe));
    let (mut g, safe, [golem, _]) = blessed(RED);
    assert!(may_target(&mut g, golem, safe));
}

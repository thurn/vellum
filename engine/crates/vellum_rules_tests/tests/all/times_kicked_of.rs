//! "Whenever you cast a kicked spell, you may have this deal damage to any target equal to the number
//! of times that spell was kicked" ([`PaidAmount::TimesKickedOf`]), with test-only cards (see CR 702.33d
//! and CR 608.2h).

use vellum_card::prelude::*;
use vellum_card::{CastingOption, Castings, SpecIx};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::FaceIx;
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const GREEN: ManaCost = ManaCost::new(0, [0, 0, 0, 0, 1, 0]);
const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static AFTERSHOCKS: CardDef = card(
    "Test Aftershocks",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked))
                .target(&TargetSpec::any_target())
                .effect(&may(
                    you(),
                    &Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(0)),
                        amount: Amount::Paid(PaidAmount::TimesKickedOf(Objects::TriggeredOn)),
                    },
                )),
        ])],
);
const KICKER: CastingOption = CastingOption::Kicker {
    cost: GREEN,
    min_x: 0,
    parts: &[],
};
/// {0} with kicker {G} and kicker {G}: "You gain 1 life."
static TWICE: CardDef = card(
    "Test Twice",
    &[Face {
        casting: &[KICKER, KICKER],
        ..FREE
    }
    .types(Types::INSTANT)
    .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// {0} with multikicker {G}: "You gain 1 life."
static OFTEN: CardDef = card(
    "Test Often",
    &[Face {
        casting: &[CastingOption::Multikicker(GREEN)],
        ..FREE
    }
    .types(Types::INSTANT)
    .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
static DENIAL: CardDef = card(
    "Test Denial",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])],
);
static TWIN: CardDef = card(
    "Test Twin",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell_keeping_targets(target()))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &AFTERSHOCKS, &TWICE, &OFTEN, &DENIAL, &TWIN]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, AFTERSHOCKS.name),
    (3, TWICE.name),
    (3, OFTEN.name),
    (2, DENIAL.name),
    (2, TWIN.name),
];

/// How a spell is kicked.
#[derive(Clone, Copy, Debug)]
enum Kicks {
    /// By the kicker costs that these options pay.
    Costs(Castings),
    /// By this many payments of multikicker.
    Often(u8),
}

/// A game in which the starting player controls the enchantment, and `caster` has cast a spell kicked
/// so.
fn cast_kicked(caster: impl Fn(&Game) -> Seat, kicks: Kicks) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, AFTERSHOCKS.name, Zone::Battlefield);
    let caster = caster(&g);
    g.main(caster);
    g.s.add_mana(caster, None, ManaColor::Green, 3).unwrap();
    match kicks {
        Kicks::Costs(costs) => {
            let slot = g.give(caster, TWICE.name, Zone::Hand);
            g.pick(Opt::Cast {
                slot,
                face: FaceIx::FRONT,
                costs,
            });
        }
        Kicks::Often(times) => {
            let slot = g.give(caster, OFTEN.name, Zone::Hand);
            g.pick(cast(slot));
            g.pick(Opt::Number(times));
        }
    }
    g
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

#[test]
fn it_deals_the_number_of_times_the_spell_was_kicked() {
    let both = Castings::only(0).with(1);
    for (kicks, dealt) in [
        (Kicks::Costs(Castings::only(0)), 1),
        (Kicks::Costs(Castings::only(1)), 1),
        (Kicks::Costs(both), 2),
        (Kicks::Often(1), 1),
        (Kicks::Often(3), 3),
    ] {
        for answer in [Opt::Yes, Opt::No] {
            let mut g = cast_kicked(|g| g.me, kicks);
            g.pick(Opt::Player(g.them));
            assert_eq!(g.s.stack().len(), 2, "it triggers once: {kicks:?}");
            g.pass_both();
            g.pick(answer);
            let dealt = if answer == Opt::Yes { dealt } else { 0 };
            assert_eq!(life(&g, g.them), 20 - dealt, "{kicks:?} {answer:?}");
        }
    }
}

#[test]
fn a_spell_not_kicked_or_an_opponents_does_not_trigger_it() {
    for (mine, kicks) in [
        (true, Kicks::Costs(Castings::NONE)),
        (true, Kicks::Often(0)),
        (false, Kicks::Costs(Castings::only(0))),
        (false, Kicks::Often(2)),
    ] {
        let g = cast_kicked(|g| if mine { g.me } else { g.them }, kicks);
        assert_eq!(g.s.stack().len(), 1, "{mine} {kicks:?}");
        assert!(g.s.triggers().is_empty());
    }
}

/// The spell is countered while the ability waits: "the effect uses the object's last known
/// information" (see CR 608.2h).
#[test]
fn a_spell_countered_in_response_still_counts() {
    let both = Castings::only(0).with(1);
    for (kicks, dealt) in [(Kicks::Costs(both), 2), (Kicks::Often(3), 3)] {
        let mut g = cast_kicked(|g| g.me, kicks);
        let spell = g.s.stack()[0].spell().unwrap().slot;
        g.pick(Opt::Player(g.them));
        let denial = g.give(g.me, DENIAL.name, Zone::Hand);
        // The spell is the only target, so nobody is asked.
        g.pick(cast(denial));
        g.pass_both();
        assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
        g.pass_both();
        g.pick(Opt::Yes);
        assert_eq!(life(&g, g.them), 20 - dealt, "{kicks:?}");
    }
}

/// See CR 707.10: "a copy of a spell isn't cast".
#[test]
fn a_copy_of_a_kicked_spell_does_not_trigger_it() {
    let mut g = cast_kicked(|g| g.me, Kicks::Often(2));
    g.pick(Opt::Player(g.them));
    let twin = g.give(g.me, TWIN.name, Zone::Hand);
    // The spell is the only target, so nobody is asked.
    g.pick(cast(twin));
    g.pass_both();
    assert_eq!(g.s.stack().len(), 3, "the spell, its trigger and the copy");
    assert!(g.s.triggers().is_empty());
}

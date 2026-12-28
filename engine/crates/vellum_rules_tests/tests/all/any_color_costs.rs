//! Spending mana as though it were mana of any color for every cost (see CR 609.4b).
//! The permission and the mana source are separate so losing either one is observable.

use vellum_card::definition::{Door, card, doors, halves, room};
use vellum_card::effect::build::{
    destroy, gain_life, if_then, if_you_do, may_pay, sequence, target, you,
};
use vellum_card::{
    Ability, CardDef, Condition, Cost, CostAction, CostPart, Face, Governed, ManaColor, ManaCost,
    ManaSet, ObjectAbility, Players, RuleChange, SUSPEND_CAST, SUSPEND_UPKEEP, Subtype, Subtypes,
    TargetSpec, Trigger, Types, When, mana,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{Memo, TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Payment, Profile};

const BLUE: ManaCost = mana("{U}");
const ARTIFACT: Face = Face::EMPTY.types(Types::ARTIFACT).cost(ManaCost::NONE);
const BEAR: Face = Face::EMPTY
    .types(Types::CREATURE)
    .power_toughness(2, 2)
    .cost(BLUE);
const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

static PERMISSION: CardDef = card(
    "Test Permission",
    &[ARTIFACT.abilities(&[Ability::rule_change(&rule(
        Governed::SpendAsAnyColorForAnything,
    ))])],
);
/// "Players may spend mana as though it were mana of any color."
static LATTICE: CardDef = card(
    "Test Lattice",
    &[ARTIFACT.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        ..rule(Governed::SpendAsAnyColorForAnything)
    })])],
);
static SOURCE: CardDef = card(
    "Test Colorless Source",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);
static HYBRID: CardDef = card(
    "Test Hybrid",
    &[BEAR
        .cost(mana("{U}{B/R}"))
        .abilities(&[Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::SpentMana(mana("{C}{C}")))
            .effect(&gain_life(you(), 1))])],
);
static STRICT: CardDef = card("Test Strict", &[BEAR.cost(mana("{C}"))]);
static DEVICE: CardDef = card(
    "Test Device",
    &[ARTIFACT.abilities(&[
        Ability::activated(Cost::mana(BLUE)).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(BLUE, &[CostPart::DISCARD]))
            .in_hand()
            .effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(BLUE, &[CostPart::This(CostAction::Exile)]))
            .in_graveyard()
            .effect(&gain_life(you(), 1)),
        Ability::activated(Cost::NONE).effect(&sequence(&[
            may_pay(you(), BLUE),
            if_then(if_you_do(), &gain_life(you(), 1)),
        ])),
    ])],
);
static BATTERY: CardDef = card(
    "Test Battery",
    &[ARTIFACT.abilities(&[Ability::mana(
        Cost::of(BLUE, &[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Colorless, 2),
    )])],
);
static SUSPENDED: CardDef = card(
    "Test Suspended",
    &[BEAR.abilities(&[Ability::suspend(1, BLUE), SUSPEND_UPKEEP, SUSPEND_CAST])],
);
static PLOT: CardDef = card(
    "Test Plot",
    &[ARTIFACT.abilities(&[Ability::rule_change(&rule(Governed::PlotFromLibraryTop))])],
);
const DOOR: Face = Face::EMPTY
    .types(Types::ENCHANTMENT)
    .subtypes(Subtypes::of(&[Subtype::Room]));
static ROOM: CardDef = room(&doors(
    "Test Hall // Test Study",
    &halves(
        DOOR.named("Test Hall").cost(BLUE),
        DOOR.named("Test Study").cost(mana("{2}")),
    ),
));
static WARD: CardDef = card(
    "Test Ward",
    &[BEAR.abilities(&[Ability::ward(Cost::mana(BLUE))])],
);
static KILL: CardDef = card(
    "Test Kill",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .cost(ManaCost::NONE)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target()))])],
);
static ECHO: CardDef = card("Test Echo", &[ARTIFACT.abilities(&[Ability::echo(BLUE)])]);
static UPKEEP: CardDef = card(
    "Test Upkeep",
    &[ARTIFACT.abilities(&[Ability::cumulative_upkeep(Cost::mana(BLUE))])],
);
static TOLL: CardDef = card(
    "Test Toll",
    &[ARTIFACT.abilities(&[Ability::rule_change(&rule(Governed::AttackCost(BLUE)))])],
);
static BLOCK: CardDef = card(
    "Test Block",
    &[BEAR.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        ..rule(Governed::BlockCost(BLUE))
    })])],
);
static LIFE: CardDef = card(
    "Test Life Payment",
    &[
        ARTIFACT.abilities(&[Ability::rule_change(&rule(Governed::LifeForMana(
            ManaColor::Blue,
        )))]),
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &SOURCE,
    &PERMISSION,
    &LATTICE,
    &HYBRID,
    &STRICT,
    &DEVICE,
    &BATTERY,
    &SUSPENDED,
    &PLOT,
    &ROOM,
    &WARD,
    &KILL,
    &ECHO,
    &UPKEEP,
    &TOLL,
    &BLOCK,
    &LIFE,
]);
const DECK: &Decklist = &[
    (12, LAND.name),
    (4, SOURCE.name),
    (2, PERMISSION.name),
    (2, LATTICE.name),
    (2, HYBRID.name),
    (2, STRICT.name),
    (2, DEVICE.name),
    (2, BATTERY.name),
    (2, SUSPENDED.name),
    (2, PLOT.name),
    (2, ROOM.name),
    (2, WARD.name),
    (2, KILL.name),
    (2, ECHO.name),
    (2, UPKEEP.name),
    (2, TOLL.name),
    (2, BLOCK.name),
    (2, LIFE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn funded() -> (Game, Slot) {
    let mut g = game();
    g.give(g.me, PERMISSION.name, Zone::Battlefield);
    let land = g.give(g.me, SOURCE.name, Zone::Battlefield);
    (g, land)
}

fn activate(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

#[test]
fn only_the_controller_can_spend_colorless_on_colored_and_hybrid_symbols() {
    let (mut g, _) = funded();
    g.give(g.me, SOURCE.name, Zone::Battlefield);
    let mine = g.give(g.me, HYBRID.name, Zone::Hand);
    for _ in 0..2 {
        g.give(g.them, SOURCE.name, Zone::Battlefield);
    }
    let theirs = g.give(g.them, HYBRID.name, Zone::Hand);
    g.main(g.them);
    assert!(!g.offers_cast(theirs));
    g.main(g.me);
    g.pick(cast(mine));
    g.pass_both();
    assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
    g.pass_both();
    assert_eq!(
        g.s.player(g.me).life(),
        21,
        "the mana spent was still colorless"
    );
}

#[test]
fn a_permission_for_every_player_lets_each_of_them_cast_and_activate() {
    for mine in [true, false] {
        let mut g = game();
        g.give(g.me, LATTICE.name, Zone::Battlefield);
        let player = if mine { g.me } else { g.them };
        let lands = [(); 2].map(|()| g.give(player, SOURCE.name, Zone::Battlefield));
        let spell = g.give(player, HYBRID.name, Zone::Hand);
        let device = g.give(player, DEVICE.name, Zone::Battlefield);
        g.main(player);
        let d = g.current();
        assert!(index_of(&d, activate(device, 0)).is_some());
        g.pick(cast(spell));
        g.pass_both();
        assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
        assert!(lands.into_iter().all(|land| g.s.object(land).is_tapped()));
    }
}

#[test]
fn colored_mana_cannot_pay_a_colorless_symbol() {
    let mut g = game();
    g.give(g.me, PERMISSION.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let card = g.give(g.me, STRICT.name, Zone::Hand);
    assert!(!g.offers_cast(card));
}

#[test]
fn an_activation_uses_the_permission_in_every_zone() {
    for (zone, index, after) in [
        (Zone::Battlefield, 0, Zone::Battlefield),
        (Zone::Hand, 1, Zone::Graveyard),
        (Zone::Graveyard, 2, Zone::Exile),
    ] {
        let (mut g, land) = funded();
        let slot = g.give(g.me, DEVICE.name, zone);
        g.pick(activate(slot, index));
        assert!(g.s.object(land).is_tapped());
        assert_eq!(g.s.object(slot).zone(), after);
        g.pass_both();
        assert_eq!(g.s.player(g.me).life(), 21);
    }
}

#[test]
fn a_mana_ability_can_pay_its_price_at_priority() {
    let (mut g, land) = funded();
    let slot = g.give(g.me, BATTERY.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Hand);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    g.pick(activate(slot, 0));
    assert!(g.s.object(land).is_tapped());
    assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Colorless], 2);
}

#[test]
fn the_price_still_offers_to_pay_a_colored_symbol_with_life() {
    let (mut g, land) = funded();
    let slot = g.give(g.me, BATTERY.name, Zone::Battlefield);
    g.give(g.me, LIFE.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Hand);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    g.pick(activate(slot, 0));
    g.pick(Opt::Number(1));
    assert_eq!(g.s.player(g.me).life(), 18);
    assert!(!g.s.object(land).is_tapped());
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Colorless], 2);
}

#[test]
fn a_mana_ability_can_pay_its_price_inside_a_spell_payment() {
    let (mut g, land) = funded();
    let slot = g.give(g.me, BATTERY.name, Zone::Battlefield);
    let spell = g.give(g.me, HYBRID.name, Zone::Hand);
    g.current();
    assert_eq!(
        crate::facade::reference::reference_sequences(&g.s, &g.t, g.me, mana("{2}")),
        Some(true)
    );
    g.pick(cast(spell));
    assert!(g.s.object(land).is_tapped());
    assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

#[test]
fn suspend_pays_for_a_special_action_from_hand() {
    let (mut g, land) = funded();
    let slot = g.give(g.me, SUSPENDED.name, Zone::Hand);
    g.pick(activate(slot, 0));
    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    assert!(g.s.object(land).is_tapped());
}

#[test]
fn turning_a_manifested_creature_face_up_pays_its_mana_cost() {
    let (mut g, land) = funded();
    let slot = g.give(g.me, WARD.name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    g.s.board().remember(slot, Memo::Manifested).unwrap();
    g.pick(Opt::TurnFaceUp(slot));
    assert_eq!(g.s.object(slot).face(), FaceIx::FRONT);
    assert!(g.s.object(land).is_tapped());
}

#[test]
fn manual_payment_keeps_the_unpaid_colored_symbols() {
    let (mut g, _) = funded();
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    let slot = g.give(g.me, HYBRID.name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    g.s.board().remember(slot, Memo::Manifested).unwrap();
    let _ = g.s.add_mana(g.me, None, ManaColor::Colorless, 2).unwrap();
    g.pick(Opt::TurnFaceUp(slot));
    assert_eq!(g.current().prompt.cost, mana("{U}{B/R}"));
    g.pick(Opt::Pool(ManaColor::Colorless));
    assert_eq!(g.current().prompt.cost, mana("{B/R}"));
    g.pick(Opt::Pool(ManaColor::Colorless));
    assert_eq!(g.s.object(slot).face(), FaceIx::FRONT);
}

#[test]
fn unlocking_a_door_pays_its_cost() {
    let (mut g, land) = funded();
    let slot = g.give(g.me, ROOM.name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::LOCKED);
    g.pick(Opt::Unlock {
        slot,
        door: Door::Left,
    });
    assert!(g.s.object(land).is_tapped());
    assert_ne!(g.s.object(slot).face(), FaceIx::LOCKED);
}

#[test]
fn plotting_the_top_card_pays_its_cost() {
    let (mut g, land) = funded();
    g.give(g.me, PLOT.name, Zone::Battlefield);
    let slot = g.on_top(g.me, WARD.name);
    g.pick(Opt::PlotTop(slot));
    assert!(g.s.object(land).is_tapped());
    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
}

#[test]
fn ward_uses_the_targeting_players_permission() {
    let (mut g, land) = funded();
    let target = g.give(g.them, WARD.name, Zone::Battlefield);
    let spell = g.give(g.me, KILL.name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(target);
    }
    g.pass_both();
    assert_eq!(g.current().prompt.cost, BLUE);
    g.pick(Opt::Yes);
    assert!(g.s.object(land).is_tapped());
    g.pass_both();
    assert_eq!(g.s.object(target).zone(), Zone::Graveyard);
}

#[test]
fn the_permission_must_still_be_in_force_when_the_effect_resolves() {
    for remaining in 0..=1 {
        let (mut g, land) = funded();
        let extra = g.give(g.me, PERMISSION.name, Zone::Battlefield);
        let device = g.give(g.me, DEVICE.name, Zone::Battlefield);
        g.pick(activate(device, 3));
        let sources: Vec<_> =
            g.s.battlefield()
                .iter()
                .copied()
                .filter(|&slot| g.s.definition_name(&g.t, slot) == PERMISSION.name)
                .collect();
        assert!(sources.contains(&extra));
        for &slot in sources.iter().skip(remaining) {
            event::move_one(
                &mut g.s,
                &g.t,
                &mut g.x.events,
                slot,
                Zone::Graveyard,
                Reason::Effect,
            )
            .unwrap();
        }
        g.pass_both();
        if remaining == 1 {
            assert_eq!(g.current().prompt.cost, BLUE);
            g.pick(Opt::Yes);
        }
        assert_eq!(g.s.object(land).is_tapped(), remaining == 1);
        assert_eq!(g.s.player(g.me).life(), 20 + remaining as i16);
    }
}

#[test]
fn echo_and_cumulative_upkeep_accept_colorless_mana() {
    for card in [&ECHO, &UPKEEP] {
        let (mut g, land) = funded();
        let slot = g.give(g.me, card.name, Zone::Hand);
        event::move_one(
            &mut g.s,
            &g.t,
            &mut g.x.events,
            slot,
            Zone::Battlefield,
            Reason::Effect,
        )
        .unwrap();
        let turn = g.s.turn().number();
        loop {
            let d = g.decide();
            if d.kind == DecisionKind::YesNo {
                assert_eq!(d.prompt.cost, BLUE);
                break;
            }
            assert!(
                g.s.turn().number() == turn
                    || g.s.turn().active() != g.me
                    || g.s.turn().step() <= TurnStep::Upkeep
            );
            g.choose(Choice(0));
        }
        g.pick(Opt::Yes);
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
        assert!(g.s.object(land).is_tapped());
    }
}

fn advance_to(g: &mut Game, kind: DecisionKind) {
    loop {
        let d = g.decide();
        if d.kind == kind {
            return;
        }
        assert_eq!(d.kind, DecisionKind::Priority);
        assert!(g.s.turn().step() <= TurnStep::DeclareBlockers);
        g.choose(Choice(0));
    }
}

#[test]
fn attacking_spends_the_attackers_mana() {
    let (mut g, land) = funded();
    let attacker = g.give(g.me, WARD.name, Zone::Battlefield);
    g.give(g.them, TOLL.name, Zone::Battlefield);
    advance_to(&mut g, DecisionKind::Attacker);
    g.pick(Opt::attack(attacker));
    assert!(g.s.object(land).is_tapped());
    assert!(g.s.object(attacker).is_attacking());
}

#[test]
fn blocking_spends_the_defenders_mana_or_life() {
    for life in [false, true] {
        let mut g = game();
        let attacker = g.give(g.me, BLOCK.name, Zone::Battlefield);
        let blocker = g.give(g.them, WARD.name, Zone::Battlefield);
        let land = g.give(g.them, SOURCE.name, Zone::Battlefield);
        g.give(g.them, PERMISSION.name, Zone::Battlefield);
        if life {
            g.give(g.them, LIFE.name, Zone::Battlefield);
        }
        advance_to(&mut g, DecisionKind::Attacker);
        g.pick(Opt::attack(attacker));
        advance_to(&mut g, DecisionKind::Blocker);
        g.pick(Opt::Block(blocker));
        if life {
            g.pick(Opt::Number(1));
        }
        assert_eq!(g.s.player(g.them).life(), if life { 18 } else { 20 });
        assert_eq!(g.s.object(land).is_tapped(), !life);
        assert!(g.s.object(blocker).is_blocking());
    }
}

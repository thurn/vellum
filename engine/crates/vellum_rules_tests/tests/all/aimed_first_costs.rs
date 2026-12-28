//! "The first activated ability you activate during your turn that targets a creature you control
//! costs {2} less to activate" and "Whenever one or more creatures you control become the target of
//! an activated ability", with test-only cards: what several targets, modes, "up to one target" and
//! {X} do to them (see CR 601.2c, see CR 601.2f). And "Remove X counters from an artifact or
//! creature you control", which one permanent pays (see CR 118.3).

use vellum_card::definition::card;
use vellum_card::effect::build::{draw, gain_life, nth_target, sequence, target, you};
use vellum_card::prelude::mana_value_is_x;
use vellum_card::{
    Ability, AbilityCost, CardDef, Cost, CostPart, Effect, Face, Filter, Modal, Mode,
    ObjectAbility, Players, RuleChange, TargetKind, TargetSpec, Trigger, Types, mana,
};

use super::cast::{BEAR, Game, ISLAND, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const PERMANENT: Face = Face {
    cost: mana("{9}"),
    types: Types::ENCHANTMENT,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// The two abilities of the module's header, on an enchantment.
static AIMER: CardDef = card(
    "Aimed Aimer",
    &[Face {
        abilities: &[
            Ability::rule_change(&RuleChange::ability_costs(
                Players::You,
                AbilityCost::first_targeting_own_creature(2),
            )),
            Ability::triggered(&Trigger::become_target_of_activated_ability(
                AbilityCost::OWN_CREATURE,
            ))
            .effect(&draw(you(), 1)),
        ],
        ..PERMANENT
    }],
);

const ONE: &[TargetSpec] = &[TargetSpec::creature()];

/// An enchantment whose abilities each untap or tap what they target.
static TOOLS: CardDef = card(
    "Aimed Tools",
    &[Face {
        abilities: &[
            // 0: "{4}: Untap target creature and another target creature."
            Ability::activated(Cost::mana(mana("{4}")))
                .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
                .effect(&sequence(&[
                    Effect::Untap(target()),
                    Effect::Untap(nth_target(1)),
                ])),
            // 1: "{2}: Choose one — Untap target creature; or tap target land."
            Ability::activated_modal(
                Cost::mana(mana("{2}")),
                &Modal::choose_one(&[
                    Mode::new(&Effect::Untap(target()), ONE),
                    Mode::new(
                        &Effect::Tap(target()),
                        &[TargetSpec::permanent(Filter::Types(Types::LAND))],
                    ),
                ]),
            ),
            // 2: "{2}: Untap up to one target creature. You gain 1 life."
            Ability::activated(Cost::mana(mana("{2}")))
                .target(&TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&sequence(&[Effect::Untap(target()), gain_life(you(), 1)])),
            // 3: "{X}: Untap target creature."
            Ability::activated(Cost::mana(mana("{X}")))
                .target(&TargetSpec::creature())
                .effect(&Effect::Untap(target())),
            // 4: "{X}: Untap target creature with mana value X."
            Ability::activated(Cost::mana(mana("{X}")))
                .target(&TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    mana_value_is_x(),
                ])))
                .effect(&Effect::Untap(target())),
            // 5: "{X}{2}: Untap up to X target creatures."
            Ability::activated(Cost::mana(mana("{X}{2}")))
                .target(&TargetSpec::up_to_x(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&Effect::Untap(target())),
        ],
        ..PERMANENT
    }],
);

/// A creature with mana value 4.
static GIANT: CardDef = card(
    "Aimed Giant",
    &[Face {
        cost: mana("{4}"),
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(4),
        ..PERMANENT
    }],
);

/// "Remove X counters from an artifact or creature you control: You gain 1 life."
static VAT: CardDef =
    card(
        "Aimed Vat",
        &[Face {
            abilities: &[Ability::activated(Cost::of_parts(&[
                CostPart::remove_x_counters_from_one(Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ])),
            ]))
            .effect(&gain_life(you(), 1))],
            ..PERMANENT
        }],
    );

static CARDS: CardTable = CardTable::new(&[&ISLAND, &BEAR, &AIMER, &TOOLS, &VAT, &GIANT]);
const DECK: &Decklist = &[
    (24, ISLAND.name),
    (4, BEAR.name),
    (4, AIMER.name),
    (4, TOOLS.name),
    (4, VAT.name),
    (4, GIANT.name),
];

struct Table {
    g: Game,
    tools: Slot,
    /// Two creatures of the player's.
    mine: [Slot; 2],
    theirs: Slot,
    lands: Vec<Slot>,
}

fn table(lands: usize) -> Table {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, AIMER.name, Zone::Battlefield);
    let tools = g.give(g.me, TOOLS.name, Zone::Battlefield);
    let mine = [0, 1].map(|_| g.give(g.me, BEAR.name, Zone::Battlefield));
    // One counter tells the two apart, so that a choice between them is asked.
    g.s.board()
        .set_counters(mine[1], CounterKind::PlusOne, 1)
        .unwrap();
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    let lands = (0..lands)
        .map(|_| g.give(g.me, ISLAND.name, Zone::Battlefield))
        .collect();
    Table {
        g,
        tools,
        mine,
        theirs,
        lands,
    }
}

impl Table {
    fn tool(&self, index: u8) -> Opt {
        Opt::Activate {
            slot: self.tools,
            ability: ObjectAbility::own(index),
        }
    }

    fn offers(&mut self, index: u8) -> bool {
        let option = self.tool(index);
        index_of(&self.g.current(), option).is_some()
    }

    fn tapped(&self) -> usize {
        (self.lands.iter())
            .filter(|&&land| self.g.s.object(land).is_tapped())
            .count()
    }

    fn hand(&self) -> u32 {
        self.g.s.zone(ZoneKey::Of(self.g.me, Zone::Hand)).count()
    }
}

#[test]
fn two_creatures_of_one_ability_lower_its_cost_and_draw_once() {
    let mut on = table(3);
    let hand = on.hand();
    on.g.pick(on.tool(0));
    on.g.pick_object(on.mine[0]);
    on.g.pick_object(on.mine[1]);
    assert_eq!(on.tapped(), 2, "{{4}} less {{2}}, once");
    assert_eq!(on.g.s.stack().len(), 2, "the ability and one trigger");
    while !on.g.s.stack().is_empty() {
        on.g.pass_both();
    }
    assert_eq!(on.hand(), hand + 1);
}

#[test]
fn a_later_target_may_be_the_one_that_makes_the_cost_payable() {
    let mut on = table(2);
    assert!(on.offers(0));
    on.g.pick(on.tool(0));
    // The opponent's creature leaves the cost at {4}, but one of the player's may still follow.
    on.g.pick_object(on.theirs);
    on.g.pick_object(on.mine[0]);
    assert_eq!(on.tapped(), 2);
}

#[test]
fn a_mode_is_offered_only_if_its_targets_make_it_payable() {
    let mut on = table(1);
    // {2} with one land: no mode's targets leave less than {2} once the ability is the second.
    let land = on.lands[0];
    on.g.s.board().set_tapped(land, true);
    on.g.pick(on.tool(1));
    assert_ne!(on.g.current().kind, DecisionKind::Priority);
    while on.g.current().kind != DecisionKind::Target {
        let d = on.g.current();
        assert!(
            index_of(&d, crate::facade::Opt::Number(1)).is_none(),
            "tapping a land costs {{2}}: {d:?}"
        );
        on.g.choose(Choice(0));
    }
    on.g.pick_object(on.mine[0]);
    assert_eq!(on.g.s.stack().len(), 2);
}

#[test]
fn up_to_one_target_must_be_chosen_where_only_it_makes_the_cost_payable() {
    let mut on = table(0);
    assert!(on.offers(2));
    on.g.pick(on.tool(2));
    let d = on.g.current();
    if d.kind == DecisionKind::TargetCount {
        assert!(index_of(&d, Opt::Number(0)).is_none(), "{d:?}");
        on.g.pick(Opt::Number(1));
    }
    let d = on.g.current();
    assert!(object_index(&d, on.theirs).is_none(), "{d:?}");
    on.g.pick_object(on.mine[0]);
    assert_eq!(on.g.s.stack().len(), 2);
    // The next one is not the first, and there is no mana for it.
    while !on.g.s.stack().is_empty() {
        on.g.pass_both();
    }
    assert!(!on.offers(2));
}

#[test]
fn x_counts_the_mana_that_a_target_will_take_off() {
    let mut on = table(1);
    on.g.pick(on.tool(3));
    let d = on.g.current();
    assert_eq!(d.kind, DecisionKind::X);
    assert!(index_of(&d, Opt::Number(3)).is_some(), "{d:?}");
    assert!(index_of(&d, Opt::Number(4)).is_none(), "{d:?}");
    on.g.pick(Opt::Number(3));
    let d = on.g.current();
    assert!(object_index(&d, on.theirs).is_none(), "{d:?}");
    on.g.pick_object(on.mine[0]);
    assert_eq!(on.tapped(), 1);
}

#[test]
fn x_takes_off_only_what_a_target_legal_for_that_x_does() {
    // The player's creatures have mana value 2, and the opponent's giant 4.
    let mut on = table(2);
    let them = on.g.them;
    on.g.give(them, GIANT.name, Zone::Battlefield);
    assert!(on.offers(4));
    on.g.pick(on.tool(4));
    // An X of 2 is the only one with a legal target that the player can pay for, so it is not
    // asked.
    let d = on.g.current();
    assert_eq!(d.kind, DecisionKind::Target, "{d:?}");
    on.g.pick_object(on.mine[0]);
    assert_eq!(on.tapped(), 0, "{{2}} less {{2}}");
}

#[test]
fn an_x_that_allows_no_target_takes_nothing_off() {
    assert!(
        !table(0).offers(5),
        "{{2}} for X of 0, or {{1}} for 1, with no land"
    );
    let mut on = table(2);
    on.g.pick(on.tool(5));
    let d = on.g.current();
    assert_eq!(d.kind, DecisionKind::X);
    assert!(
        index_of(&d, Opt::Number(2)).is_some(),
        "{{4}} less {{2}}: {d:?}"
    );
    assert!(index_of(&d, Opt::Number(3)).is_none(), "{d:?}");
}

#[test]
fn one_permanent_gives_every_counter_and_its_controller_says_of_which_kinds() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let vat = g.give(g.me, VAT.name, Zone::Battlefield);
    let [mixed, plain] = [0, 1].map(|_| g.give(g.me, BEAR.name, Zone::Battlefield));
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    for (slot, kind, n) in [
        (mixed, CounterKind::PlusOne, 2),
        (mixed, CounterKind::Charge, 2),
        (plain, CounterKind::PlusOne, 2),
        (theirs, CounterKind::PlusOne, 9),
    ] {
        g.s.board().set_counters(slot, kind, n).unwrap();
    }
    g.pick(Opt::Activate {
        slot: vat,
        ability: ObjectAbility::own(0),
    });
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(d.len(), 5, "0 to the 4 on one of them: {d:?}");
    g.pick(Opt::Number(2));
    let d = g.current();
    assert_eq!(d.len(), 2, "either of the player's creatures: {d:?}");
    g.pick_object(mixed);
    for kind in [CounterKind::Charge, CounterKind::PlusOne] {
        g.pick(Opt::Number(kind as u8));
    }
    let on = |slot, kind| g.s.counters_of(slot, kind);
    assert_eq!(on(mixed, CounterKind::Charge), 1);
    assert_eq!(on(mixed, CounterKind::PlusOne), 1);
    assert_eq!(on(plain, CounterKind::PlusOne), 2);
    assert_eq!(g.s.stack().len(), 1);
}

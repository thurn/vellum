//! Suspected and harnessed permanents (see CR 701.60, CR 701.64), a cost that taps two
//! permanents as an ability resolves (see CR 118.12), and "whenever a creature you control
//! attacks", through test devices.
//!
//! Implements: none. Exercises what no scenario of a card shows: an effect that takes a
//! suspected creature's abilities away later, a second suspecting, the end of the status as
//! the creature leaves or an effect ends it, a creature that can't become suspected, and one trigger for each attacker the filter accepts.

use vellum_card::prelude::*;
use vellum_kernel::memos::ObjectMarks;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};
use vellum_card::ObjectAbility;

/// "{0}: Suspect target creature.", "{0}: Target creature loses all abilities.", "{0}: Harness
/// this.", "∞ — {0}: You gain 3 life.", "{0}: You may tap two untapped creatures you control. If
/// you do, you gain 5 life." and "Whenever a creature you control with flying attacks, you gain
/// 1 life."
static DEVICE: CardDef = card(
    "Test Device",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&Effect::Keyword(&KeywordEffect::Designation(
                    DesignationEffect::Suspect(target()),
                ))),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::LoseAllAbilities],
                    Duration::EndOfTurn,
                )),
            Ability::activated(Cost::NONE).effect(&Effect::Keyword(&KeywordEffect::Harness)),
            Ability::activated(Cost::NONE)
                .effect(&gain_life(Players::You, 3))
                .infinity(),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                may_pay_cost(
                    Players::You,
                    Cost::of_parts(&[CostPart::tap_n(Filter::Types(Types::CREATURE), 2)]),
                ),
                if_then(if_you_do(), &gain_life(Players::You, 5)),
            ])),
            Ability::triggered(&Trigger::of(
                TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::FLYING),
                ])),
            ))
            .effect(&gain_life(Players::You, 1)),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Unsuspect(
                        target(),
                    ))),
                    if_then(if_you_do(), &gain_life(Players::You, 7)),
                ])),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&sequence(&[
                    Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                        target(),
                    ))),
                    if_then(if_you_do(), &gain_life(Players::You, 11)),
                ])),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::creature())
                .effect(&may(
                    Players::You,
                    &Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                        target(),
                    ))),
                )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 3/3 with menace that can't become suspected.
static ELK: CardDef = card(
    "Test Elk",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        keywords: Keywords::MENACE,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BecomeSuspected(Objects::This),
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 with menace.
static IMP: CardDef = card(
    "Test Imp",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        keywords: Keywords::MENACE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A vanilla 2/2.
static CALF: CardDef = card(
    "Test Calf",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 with flying.
static BIRD: CardDef = card(
    "Test Bird",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        keywords: Keywords::FLYING,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DEVICE, &CALF, &BIRD, &ELK, &IMP]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Device"),
    (4, "Test Calf"),
    (4, "Test Bird"),
    (4, "Test Elk"),
    (4, "Test Imp"),
];

fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    (g, device)
}

const fn ability(device: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    }
}

/// Activates the device's ability `index` at `on` and resolves it.
fn use_on(g: &mut Game, device: Slot, index: u8, on: Slot) {
    g.pick(ability(device, index));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(on);
    }
    g.pass_both();
}

fn suspected(g: &Game, slot: Slot) -> bool {
    g.s.marks(slot).contains(ObjectMarks::SUSPECTED)
}

fn has(g: &Game, slot: Slot, keywords: Keywords) -> bool {
    g.s.derived(slot).keywords.contains(keywords)
}

const GIVEN: Keywords = Keywords::MENACE.union(Keywords::CANT_BLOCK);

/// See CR 701.60c: it has menace and "This creature can't block" while it is suspected.
#[test]
fn a_suspected_creature_has_menace_and_cant_block_until_it_leaves() {
    let (mut g, device) = game();
    let me = g.me;
    let calf = g.give(me, CALF.name, Zone::Battlefield);
    use_on(&mut g, device, 0, calf);
    assert!(suspected(&g, calf) && has(&g, calf, GIVEN));

    // See CR 701.60d: it can't become suspected again, which changes nothing.
    use_on(&mut g, device, 0, calf);
    assert!(suspected(&g, calf) && has(&g, calf, GIVEN));

    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        calf,
        Zone::Hand,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    assert!(!suspected(&g, calf), "a new object (CR 400.7)");
}

/// See CR 613.7: the later effect takes away what the suspecting gave, and the creature is
/// still suspected. One suspected after it lost its abilities has both.
#[test]
fn a_suspected_creature_loses_both_abilities_to_a_later_effect() {
    let (mut g, device) = game();
    let me = g.me;
    let calf = g.give(me, CALF.name, Zone::Battlefield);
    let bird = g.give(me, BIRD.name, Zone::Battlefield);
    use_on(&mut g, device, 0, calf);
    use_on(&mut g, device, 1, calf);
    assert!(suspected(&g, calf));
    assert!(!g.s.derived(calf).keywords.intersects(GIVEN));

    use_on(&mut g, device, 1, bird);
    use_on(&mut g, device, 0, bird);
    assert!(has(&g, bird, GIVEN) && !has(&g, bird, Keywords::FLYING));
}

/// See CR 701.60a: an effect ends the status, and what came with it, for the creature it names
/// alone. Menace from anything else stays, and the creature can become suspected again.
#[test]
fn a_creature_that_is_no_longer_suspected_keeps_only_its_own_menace() {
    let (mut g, device) = game();
    let me = g.me;
    let life = |g: &Game| g.s.player(me).life();
    let imp = g.give(me, IMP.name, Zone::Battlefield);
    let calf = g.give(me, CALF.name, Zone::Battlefield);
    use_on(&mut g, device, 0, imp);
    use_on(&mut g, device, 0, calf);
    let before = life(&g);

    use_on(&mut g, device, 6, imp);
    assert!(!suspected(&g, imp) && has(&g, imp, Keywords::MENACE));
    assert!(!has(&g, imp, Keywords::CANT_BLOCK));
    assert!(suspected(&g, calf) && has(&g, calf, GIVEN));
    assert_eq!(life(&g), before + 7, "it stopped being suspected");

    // It isn't suspected now, so nothing happens and "if you do" fails.
    use_on(&mut g, device, 6, imp);
    assert_eq!(life(&g), before + 7);

    use_on(&mut g, device, 0, imp);
    assert!(suspected(&g, imp) && has(&g, imp, GIVEN));
    use_on(&mut g, device, 6, imp);
    assert!(!has(&g, imp, Keywords::CANT_BLOCK));
}

/// See CR 101.2: suspecting it does nothing, "if you do" fails, and "you may suspect it" asks
/// nothing (see CR 608.2d). It may still be the target.
#[test]
fn a_creature_that_cant_become_suspected_stays_as_it_is() {
    let (mut g, device) = game();
    let me = g.me;
    let elk = g.give(me, ELK.name, Zone::Battlefield);
    let calf = g.give(me, CALF.name, Zone::Battlefield);
    let before = g.s.player(me).life();
    use_on(&mut g, device, 7, elk);
    assert!(!suspected(&g, elk) && !has(&g, elk, Keywords::CANT_BLOCK));
    assert_eq!(g.s.player(me).life(), before);

    use_on(&mut g, device, 8, elk);
    assert_eq!(g.current().kind, DecisionKind::Priority);

    // Without its ability it can.
    use_on(&mut g, device, 1, elk);
    use_on(&mut g, device, 7, elk);
    assert!(suspected(&g, elk));
    assert_eq!(g.s.player(me).life(), before + 11);

    // One that already is suspected is asked about no more than one that can't become so.
    use_on(&mut g, device, 7, calf);
    use_on(&mut g, device, 8, calf);
    assert_eq!(g.current().kind, DecisionKind::Priority);
}

/// "Creatures can't have flying." and "{0}: Suspect each creature.", which gives keywords in a game
/// that forbids one.
static WARDEN: CardDef = card(
    "Test Warden",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::Types(Types::CREATURE)),
                condition: None,
                modifications: &[
                    Modification::LoseKeywords(Keywords::FLYING),
                    Modification::CantHaveKeywords(Keywords::FLYING),
                ],
            }),
            Ability::activated(Cost::NONE).effect(&Effect::Keyword(&KeywordEffect::Designation(
                DesignationEffect::Suspect(permanents(Filter::Types(Types::CREATURE))),
            ))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static WARDEN_CARDS: CardTable = CardTable::new(&[&LAND, &DEVICE, &CALF, &WARDEN]);

/// See CR 701.60a: of two creatures one instruction suspected, only the one an effect names stops
/// being suspected, also where the game's cards forbid a keyword.
#[test]
fn creatures_suspected_together_stop_being_suspected_apart() {
    let deck: &Decklist = &[
        (30, "Test Land"),
        (1, "Test Device"),
        (4, "Test Calf"),
        (1, "Test Warden"),
    ];
    let mut g = Game::with(&WARDEN_CARDS, deck, Profile::EXACT);
    let me = g.me;
    let device = g.give(me, DEVICE.name, Zone::Battlefield);
    let warden = g.give(me, WARDEN.name, Zone::Battlefield);
    let [a, b] = [(); 2].map(|()| g.give(me, CALF.name, Zone::Battlefield));
    g.pick(ability(warden, 1));
    g.pass_both();
    assert!(has(&g, a, GIVEN) && has(&g, b, GIVEN));

    use_on(&mut g, device, 6, a);
    assert!(!suspected(&g, a) && !g.s.derived(a).keywords.intersects(GIVEN));
    assert!(suspected(&g, b) && has(&g, b, GIVEN));
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| d.candidates.option(Choice(u16::try_from(i).unwrap())) == Some(opt))
}

/// See CR 702.186b: the permanent has its ∞ ability as long as it's harnessed.
#[test]
fn an_infinity_ability_is_there_once_its_permanent_is_harnessed() {
    let (mut g, device) = game();
    assert!(!offers(&mut g, ability(device, 3)));
    use_on(&mut g, device, 2, device);
    assert!(g.s.marks(device).contains(ObjectMarks::HARNESSED));
    assert!(offers(&mut g, ability(device, 3)));
    use_on(&mut g, device, 3, device);
    assert_eq!(g.s.player(g.me).life(), 23);
}

/// The creatures tapped are picked one at a time, and Done at the first pick declines.
#[test]
fn a_tap_payment_takes_two_untapped_creatures_or_is_declined() {
    let (mut g, device) = game();
    let me = g.me;
    let calf = g.give(me, CALF.name, Zone::Battlefield);
    use_on(&mut g, device, 4, calf);
    assert_eq!(
        g.current().kind,
        DecisionKind::Priority,
        "one creature can't pay for two (CR 118.3)"
    );
    let bird = g.give(me, BIRD.name, Zone::Battlefield);
    let other = g.give(me, CALF.name, Zone::Battlefield);

    use_on(&mut g, device, 4, calf);
    assert_eq!(g.current().prompt.purpose, Purpose::TapCost);
    g.pick(Opt::Done);
    assert!(!g.s.object(calf).is_tapped());
    assert_eq!(g.s.player(me).life(), 20);

    use_on(&mut g, device, 4, calf);
    // The two Calves are alike, so which of them is the second is not asked.
    g.pick(Opt::Object(bird));
    assert!(g.s.object(bird).is_tapped());
    assert_ne!(g.s.object(calf).is_tapped(), g.s.object(other).is_tapped());
    assert_eq!(g.s.player(me).life(), 25);
}

/// See CR 603.2c: two attackers that the filter accepts trigger the ability twice, and one that
/// it does not accept doesn't.
#[test]
fn each_attacker_the_filter_accepts_triggers_the_ability() {
    let (mut g, _) = game();
    let me = g.me;
    for name in [BIRD.name, CALF.name, BIRD.name] {
        g.give(me, name, Zone::Battlefield);
    }
    loop {
        let d = g.decide();
        match d.kind {
            // Every creature attacks, in the order they are offered.
            DecisionKind::Attacker => {
                let attacks = (0..d.len())
                    .filter_map(|i| d.candidates.option(Choice(u16::try_from(i).unwrap())))
                    .find(|&opt| opt != Opt::Done);
                g.pick(attacks.unwrap_or(Opt::Done));
            }
            _ if g.s.turn().step() >= TurnStep::EndOfCombat => break,
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(g.s.player(me).life(), 22);
}

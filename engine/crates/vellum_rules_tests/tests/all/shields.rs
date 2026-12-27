//! Umbra armor of an indestructible Aura (CR 702.89a), and limits on untapping
//! ([CR 502.3]) that meet a stun counter and a stack of identical tokens: cases that no card in
//! the rules library's scenarios shows.
//!
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023

use vellum_card::effect::build::permanents;
use vellum_card::effect::build::{
    damage_from, deals_prevented_damage, destroy, exchange_control, exile, prevent_from_to,
    prevent_next_amount_then, return_to_battlefield, sequence, target, this,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Cost, Effect, Face, Filter, Governed, Keywords, LayerSpec, ManaCost,
    Modification, Objects, Players, Purpose, Recipients, Replacement, RuleChange, SpecIx, Subtype,
    SubtypeWords, Subtypes, TargetSpec, Types, When,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use super::shield_counters::settle;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{
    CardTable, Choice, DecisionKind, GameTable, Large, Opt, Profile, Replay, Scratch, State, Step,
    apply, next,
};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..FREE
    }],
);
/// "Enchant creature", indestructible, with umbra armor.
static ETERNAL_UMBRA: CardDef = card(
    "Test Eternal Umbra",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        keywords: Keywords::INDESTRUCTIBLE,
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::umbra_armor(),
        ],
        ..FREE
    }],
);
/// An Aura with no ability of its own.
static PLAIN_AURA: CardDef = card(
    "Test Plain Aura",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        abilities: &[Ability::spell().target(&TargetSpec::creature())],
        ..FREE
    }],
);
static YOUR_PERMANENTS: Objects = permanents(Filter::Whose(&Players::You));
/// "Auras attached to permanents you control have umbra armor."
static MYSTIC: CardDef = card(
    "Test Mystic",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&YOUR_PERMANENTS),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::umbra_armor()])],
);
static REMOVAL: CardDef = card(
    "Test Removal",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);
/// "Prevent the next 2 damage that would be dealt to target creature this turn. If damage is
/// prevented this way, this deals that much damage to any target."
static REWARD: CardDef = card(
    "Test Reward",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::any_target()])
            .effect(&prevent_next_amount_then(&Amount::Fixed(2), 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage()),
    ])],
);
static ZAP: CardDef = card(
    "Test Zap",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(2),
        })])],
);
/// An artifact whose card puts stun counters, so the game's table reads them.
static RELIC: CardDef = card(
    "Test Relic",
    &[FREE.types(Types::ARTIFACT).abilities(&[Ability::replacing(
        &Replacement::enters_with_counters(CounterKind::Stun, &Amount::Fixed(1)),
    )])],
);

/// "Players can't untap more than [limit] artifacts during their untap steps."
const fn artifact_limit(limit: u8) -> RuleChange {
    RuleChange {
        players: Players::EachPlayer,
        what: Governed::UntapAtMost {
            permanents: Filter::Types(Types::ARTIFACT),
            limit,
        },
        when: When::Never,
    }
}

static ONE: RuleChange = artifact_limit(1);
static TWO: RuleChange = artifact_limit(2);
static LIMIT_ONE: CardDef = card(
    "Test Limit One",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ONE)])],
);
static LIMIT_TWO: CardDef = card(
    "Test Limit Two",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TWO)])],
);

/// A 3/3 with "{0}: Prevent all damage that would be dealt to this creature by target creature
/// this turn."
static FORTIFIER: CardDef = card(
    "Test Fortifier",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&prevent_from_to(target(), this()))],
        ..FREE
    }],
);
/// A 2/2 with "{0}: This creature deals 2 damage to any target." and "{0}: This creature deals
/// 2 damage to any target and the damage can't be prevented."
static PINGER: CardDef = card(
    "Test Pinger",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::any_target())
                .effect(&damage_from(
                    this(),
                    &Recipients::target(vellum_card::SpecIx::new(0)),
                    Amount::Fixed(2),
                )),
            Ability::activated(Cost::NONE)
                .target(&TargetSpec::any_target())
                .effect(&Effect::DealDamageUnpreventable {
                    to: Recipients::target(vellum_card::SpecIx::new(0)),
                    amount: Amount::Fixed(2),
                }),
        ],
        ..FREE
    }],
);
static SWAP: CardDef = card(
    "Test Swap",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(&exchange_control(target(), Objects::Target(SpecIx::new(1))))])],
);
static FLICKER: CardDef = card(
    "Test Flicker",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            return_to_battlefield(Objects::Those),
        ]))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &ETERNAL_UMBRA,
    &REMOVAL,
    &REWARD,
    &ZAP,
    &RELIC,
    &LIMIT_ONE,
    &LIMIT_TWO,
    &FORTIFIER,
    &PINGER,
    &SWAP,
    &FLICKER,
    &PLAIN_AURA,
    &MYSTIC,
]);

const DECK: &[(u8, &str)] = &[
    (22, LAND.name),
    (2, BEAR.name),
    (2, ETERNAL_UMBRA.name),
    (2, REMOVAL.name),
    (2, REWARD.name),
    (2, ZAP.name),
    (4, RELIC.name),
    (2, LIMIT_ONE.name),
    (2, LIMIT_TWO.name),
    (2, FORTIFIER.name),
    (4, PINGER.name),
    (2, SWAP.name),
    (2, FLICKER.name),
    (2, PLAIN_AURA.name),
    (2, MYSTIC.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

#[test]
fn an_indestructible_umbra_saves_its_creature_and_stays() {
    let mut g = game();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let umbra = g.give(me, ETERNAL_UMBRA.name, Zone::Battlefield);
    g.s.board().attach(umbra, bear);
    settle(&mut g);
    for _ in 0..2 {
        let removal = g.give(me, REMOVAL.name, Zone::Hand);
        // The one creature is the spell's only target, chosen without asking.
        g.pick(cast(removal));
        g.pass_both();
        assert_eq!(g.s.object(bear).zone(), Zone::Battlefield);
        assert_eq!(g.s.object(umbra).attached_to(), Some(bear));
    }
}

/// Passes and declares nothing until the untap step asks which permanents untap.
fn next_untap_question(g: &mut Game) {
    loop {
        let d = g.decide();
        if d.prompt.purpose == Purpose::Untap {
            return;
        }
        match d.kind {
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

#[test]
fn a_stunned_permanent_uses_the_choice_and_stays_tapped() {
    let mut g = game();
    let me: Seat = g.me;
    g.give(me, LIMIT_ONE.name, Zone::Battlefield);
    let relics: [Slot; 2] = std::array::from_fn(|_| {
        let relic = g.give(me, RELIC.name, Zone::Battlefield);
        g.s.board().set_tapped(relic, true);
        relic
    });
    let [stunned, other] = relics;
    g.s.board()
        .set_counters(stunned, CounterKind::Stun, 1)
        .unwrap();
    settle(&mut g);
    next_untap_question(&mut g);
    g.pick(Opt::Object(stunned));
    g.decide();
    assert_eq!(g.s.counters_of(stunned, CounterKind::Stun), 0);
    assert!(g.s.object(stunned).is_tapped());
    assert!(g.s.object(other).is_tapped());
}

#[test]
fn a_limit_untaps_that_many_tokens_of_a_stack() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::<Large>::deal(&t, 42, Profile::EXACT).unwrap();
    let mut x = Scratch::new();
    let mut placed = None;
    // The other player's first untap step follows the turn in which the tokens are made.
    let owner = loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(outcome) => panic!("{outcome:?}"),
        };
        if d.kind == DecisionKind::Priority && placed.is_none() {
            let owner = s.next_player(s.turn().active());
            let limit =
                super::stacks::put_token_stack_on_battlefield(&t, &mut s, owner, &LIMIT_TWO, 1);
            let stack = super::stacks::put_token_stack_on_battlefield(&t, &mut s, owner, &RELIC, 5);
            assert_ne!(limit, stack);
            s.board().set_tapped(stack, true);
            placed = Some(owner);
            continue;
        }
        if let Some(owner) = placed
            && s.turn().active() == owner
        {
            break owner;
        }
        let i = match d.kind {
            DecisionKind::Priority => (0..d.len())
                .find(|&i| d.candidates.option(Choice(i as u16)) == Some(Opt::Pass))
                .expect("a pass"),
            _ => 0,
        };
        apply(&mut s, &t, &mut x, &mut Replay, Choice(i as u16));
    };
    let relics = s
        .in_zone(Zone::Battlefield)
        .filter(|slot| s.controller(slot) == owner && s.types(&t, slot).contains(Types::ARTIFACT));
    let tapped = relics.filter(|slot| s.object(slot).is_tapped());
    assert_eq!(s.count_objects(relics), 5);
    assert_eq!(s.count_objects(tapped), 3, "two of the five untap");
}

/// A second target that is illegal as the spell resolves is dealt nothing, nor is anyone else, and
/// the damage to the first is prevented all the same ([CR 608.2b]): "Other parts of the effect for
/// which those targets are not illegal may still affect them." Here because Forge has the spell
/// damage each player.
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[test]
fn a_shield_prevents_damage_with_its_spells_second_target_gone() {
    for responds in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let mine = g.give(me, BEAR.name, Zone::Battlefield);
        let theirs = g.give(them, BEAR.name, Zone::Battlefield);
        let reward = g.give(me, REWARD.name, Zone::Hand);
        g.pick(cast(reward));
        g.pick_object(mine);
        g.pick(Opt::Object(theirs));
        if responds {
            let removal = g.give(me, REMOVAL.name, Zone::Hand);
            g.pick(cast(removal));
            g.pick_object(theirs);
            g.pass_both();
        }
        g.pass_both();
        let zap = g.give(me, ZAP.name, Zone::Hand);
        g.pick(cast(zap));
        if !responds {
            g.pick_object(mine);
        }
        g.pass_both();
        g.decide();
        assert_eq!(g.s.object(mine).zone(), Zone::Battlefield);
        // Without the response, the 2 damage prevented was dealt to it.
        assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
        for player in [me, them] {
            assert_eq!(g.s.player(player).life(), 20);
        }
    }
}

/// `prevent_from_to` prevents repeated hits from the targeted source to the shielded permanent
/// only, never damage to its controller, from another source, after a zone change, or when
/// unpreventable, and persists across a control change.
#[test]
fn prevent_from_to_scopes_to_source_and_recipient_identities() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let fortifier = g.give(me, FORTIFIER.name, Zone::Battlefield);
    let pinger = g.give(them, PINGER.name, Zone::Battlefield);
    let other = g.give(them, PINGER.name, Zone::Battlefield);
    let blocker = g.give(them, BEAR.name, Zone::Battlefield);

    // Shield fortifier from pinger.
    g.pick(Opt::Activate {
        slot: fortifier,
        ability: crate::facade::card::ObjectAbility::own(0),
    });
    g.pick_object(pinger);
    g.pass_both();

    // Repeated noncombat hits from pinger to fortifier are prevented.
    for _ in 0..2 {
        g.pick(Opt::Pass);
        g.pick(Opt::Activate {
            slot: pinger,
            ability: crate::facade::card::ObjectAbility::own(0),
        });
        g.pick(Opt::Object(fortifier));
        g.pass_both();
        assert_eq!(g.s.object(fortifier).damage(), 0);
    }

    // Combat damage from blocker to fortifier is also prevented when fortifier attacks and blocker
    // blocks it (blocker dies to fortifier's 3 power, fortifier takes 0).
    g.pick(Opt::Activate {
        slot: fortifier,
        ability: crate::facade::card::ObjectAbility::own(0),
    });
    g.pick_object(blocker);
    g.pass_both();
    g.at(me, crate::facade::TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        if g.s.turn().step() == crate::facade::TurnStep::PostcombatMain {
            break;
        }
        match d.kind {
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker if g.s.object(fortifier).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(fortifier)),
            DecisionKind::Blocker if g.s.object(blocker).is_blocking() => g.pick(Opt::Done),
            DecisionKind::Blocker => g.pick(Opt::Block(blocker)),
            _ => g.choose(Choice(0)),
        }
    }
    assert_eq!(g.s.object(fortifier).damage(), 0, "combat damage prevented");
    assert_eq!(g.s.object(blocker).zone(), Zone::Graveyard);

    // Damage from pinger to fortifier's controller is NOT prevented.
    g.pick(Opt::Pass);
    g.pick(Opt::Activate {
        slot: pinger,
        ability: crate::facade::card::ObjectAbility::own(0),
    });
    g.pick(Opt::Player(me));
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 18);

    // Damage from another source to fortifier is NOT prevented.
    g.pick(Opt::Pass);
    g.pick(Opt::Activate {
        slot: other,
        ability: crate::facade::card::ObjectAbility::own(0),
    });
    g.pick(Opt::Object(fortifier));
    g.pass_both();
    assert_eq!(g.s.object(fortifier).damage(), 2);

    // Control change of both source and recipient does not break the shield.
    let swap = g.give(me, SWAP.name, Zone::Hand);
    g.pick(cast(swap));
    g.pick_object(pinger);
    g.pick_object(fortifier);
    g.pass_both();
    g.pick(Opt::Activate {
        slot: pinger,
        ability: crate::facade::card::ObjectAbility::own(0),
    });
    g.pick(Opt::Object(fortifier));
    g.pass_both();
    assert_eq!(g.s.object(fortifier).damage(), 2);

    // Unpreventable damage from pinger to fortifier IS dealt (killing the 3/3 with 2+2=4).
    g.pick(Opt::Activate {
        slot: pinger,
        ability: crate::facade::card::ObjectAbility::own(1),
    });
    g.pick(Opt::Object(fortifier));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.object(fortifier).zone(), Zone::Graveyard);
}

/// Flickering either the source or recipient ends the `prevent_from_to` shield because both
/// identities are captured at resolution (CR 400.7).
#[test]
fn prevent_from_to_does_not_survive_zone_change() {
    for flicker_source in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let fortifier = g.give(me, FORTIFIER.name, Zone::Battlefield);
        let pinger = g.give(them, PINGER.name, Zone::Battlefield);

        g.pick(Opt::Activate {
            slot: fortifier,
            ability: crate::facade::card::ObjectAbility::own(0),
        });
        g.pick_object(pinger);
        g.pass_both();

        let flicker = g.give(me, FLICKER.name, Zone::Hand);
        g.pick(cast(flicker));
        g.pick_object(if flicker_source { pinger } else { fortifier });
        g.pass_both();

        // After a zone change, pinger's damage to fortifier is no longer prevented.
        g.pick(Opt::Pass);
        g.pick(Opt::Activate {
            slot: pinger,
            ability: crate::facade::card::ObjectAbility::own(0),
        });
        g.pick(Opt::Object(fortifier));
        g.pass_both();
        assert_eq!(g.s.object(fortifier).damage(), 2);
    }
}

/// Granted umbra armor: your Aura on your creature has it, and one on an opponent's does not.
#[test]
fn an_aura_on_your_permanent_is_granted_umbra_armor() {
    for (mine, survives) in [(true, true), (false, false)] {
        let mut g = game();
        let me = g.me;
        let owner = if mine { me } else { g.them };
        g.give(me, MYSTIC.name, Zone::Battlefield);
        let bear = g.give(owner, BEAR.name, Zone::Battlefield);
        let aura = g.give(me, PLAIN_AURA.name, Zone::Battlefield);
        g.s.board().attach(aura, bear);
        settle(&mut g);
        crate::facade::reference::check_references(&g.s, &g.t).unwrap();
        let removal = g.give(me, REMOVAL.name, Zone::Hand);
        g.pick(cast(removal));
        g.pass_both();
        // State-based actions put an Aura left unattached into the graveyard.
        g.decide();
        assert_eq!(g.s.object(bear).zone() == Zone::Battlefield, survives);
        assert_eq!(g.s.object(aura).zone(), Zone::Graveyard);
    }
}

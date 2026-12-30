//! Life gained that has a player draw cards instead ([`vellum_card::Rewrite::DrawInstead`]), where
//! something else replaces the draws, with test-only cards. The other parts of what Nefarious Lich says
//! are scenarios of its card file. And a loss of the game that is replaced the next time this turn
//! ([`vellum_card::NextTime::LoseGame`]).

use vellum_card::effect::build::{gain_life, you};
use vellum_card::prelude::card;
use vellum_card::{Amount, Governed, PlayerRules, Players, Replacement, RuleChange, When};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Decklist, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "If you would gain life, draw that many cards instead."
static LICH: CardDef = card(
    "Test Lich",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::draws_instead_of_gaining(
            Players::You,
        ))])],
);
/// "If you would draw a card, you gain 2 life instead."
static WORSHIP: CardDef = card(
    "Test Worship",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::replacing(&Replacement::draws(Players::You)).effect(&gain_life(you(), 2))
        ])],
);
/// "You gain 3 life."
static GAIN: CardDef = card(
    "Test Gain",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 3))])],
);

/// "As this enters, you lose life equal to your life total."
static DRAINING: CardDef = card(
    "Test Draining Lich",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::loses_life_as_enters(
            &Amount::Life(Players::You),
        ))])],
);
/// "You can't lose life. You don't lose the game for having 0 or less life."
static UNDRAINABLE: CardDef = card(
    "Test Undrainable",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_LIFE),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &LICH, &WORSHIP, &GAIN, &DRAINING, &UNDRAINABLE]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Lich"),
    (4, "Test Worship"),
    (4, "Test Gain"),
    (4, "Test Draining Lich"),
    (4, "Test Undrainable"),
];

/// Each gain is replaced once: 3 life is three draws, each of which gains 2 life, and that gain is a
/// modified event of the first (see CR 614.5).
#[test]
fn life_gained_for_a_draw_that_replaced_a_gain_is_gained() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Lich", Zone::Battlefield);
    let first = g.give(me, "Test Gain", Zone::Hand);
    g.pick(cast(first));
    g.pass_both();
    g.decide();
    let hand = |g: &Game| g.s.zone(ZoneKey::Of(me, Zone::Hand)).count();
    assert_eq!((g.s.player(me).life(), hand(&g)), (20, 3));

    g.give(me, "Test Worship", Zone::Battlefield);
    let second = g.give(me, "Test Gain", Zone::Hand);
    g.pick(cast(second));
    g.pass_both();
    g.decide();
    assert_eq!((g.s.player(me).life(), hand(&g)), (26, 3));
}

/// Losing life as it enters is a loss like any other, so a player who can't lose life loses none
/// (see CR 119.8).
#[test]
fn a_player_who_cannot_lose_life_loses_none_as_it_enters() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Undrainable", Zone::Battlefield);
    let lich = g.give(me, "Test Draining Lich", Zone::Hand);
    g.pick(cast(lich));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.player(me).life(), 20);
}

mod next_loss {
    use vellum_card::effect::build::{
        add_player_counters, draw, lose_game, lose_life, permanents, sequence, set_life,
    };
    use vellum_card::{CounterKind, Effect, Filter, KeywordEffect, NextTime, Purpose, Recipients};

    use super::*;
    use crate::facade::{Opt, Outcome, concede};

    const fn free(types: Types, abilities: &'static [Ability]) -> Face {
        FREE.types(types).abilities(abilities)
    }

    /// "The next time you would lose the game this turn, instead draw seven cards and your life total
    /// becomes 1."
    static REVERSAL: CardDef = card(
        "Test Reversal",
        &[free(
            Types::INSTANT,
            &[
                Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextTime(
                    NextTime::LoseGame {
                        instead: &sequence(&[draw(you(), 7), set_life(you(), Amount::Fixed(1))]),
                    },
                ))),
            ],
        )],
    );
    /// "You lose the game."
    static END: CardDef = card(
        "Test End",
        &[free(
            Types::SORCERY,
            &[Ability::spell().effect(&lose_game(you()))],
        )],
    );
    /// "You lose 30 life."
    static RUIN: CardDef = card(
        "Test Ruin",
        &[free(
            Types::SORCERY,
            &[Ability::spell().effect(&lose_life(you(), 30))],
        )],
    );
    /// "This deals 2 damage to each creature. You lose 30 life."
    static CATACLYSM: CardDef = card(
        "Test Cataclysm",
        &[free(
            Types::SORCERY,
            &[Ability::spell().effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Fixed(2),
                },
                lose_life(you(), 30),
            ]))],
        )],
    );
    static BEAR: CardDef = card(
        "Test Bear",
        &[free(Types::CREATURE, &[]).power_toughness(2, 2)],
    );
    /// "You get ten poison counters."
    static VENOM: CardDef = card(
        "Test Venom",
        &[free(
            Types::SORCERY,
            &[Ability::spell().effect(&add_player_counters(you(), CounterKind::Poison, 10))],
        )],
    );
    /// "You can't lose the game."
    static ANGEL: CardDef = card(
        "Test Angel",
        &[free(
            Types::ENCHANTMENT,
            &[Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
                when: When::AsUsual,
            })],
        )],
    );
    /// "If you would lose the game, instead your life total becomes 5."
    static MIRROR: CardDef = card(
        "Test Mirror",
        &[free(
            Types::ARTIFACT,
            &[Ability::replacing(&Replacement::IF_YOU_WOULD_LOSE)
                .effect(&set_life(you(), Amount::Fixed(5)))],
        )],
    );

    static CARDS: CardTable = CardTable::new(&[
        &LAND, &REVERSAL, &END, &RUIN, &VENOM, &ANGEL, &MIRROR, &CATACLYSM, &BEAR,
    ]);
    const DECK: &Decklist = &[
        (40, LAND.name),
        (4, REVERSAL.name),
        (4, END.name),
        (4, RUIN.name),
        (2, VENOM.name),
        (2, ANGEL.name),
        (2, MIRROR.name),
        (2, CATACLYSM.name),
        (2, BEAR.name),
    ];

    fn game() -> Game {
        Game::with(&CARDS, DECK, Profile::EXACT)
    }

    /// `g.me` casts `spell`, which resolves, and the state-based actions after it are performed.
    fn resolves(g: &mut Game, spell: &CardDef) {
        let slot = g.give(g.me, spell.name, Zone::Hand);
        g.pick(cast(slot));
        g.pass_both();
    }

    fn life(g: &Game) -> i64 {
        i64::from(g.s.player(g.me).life())
    }

    fn hand(g: &Game) -> u32 {
        g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count()
    }

    fn lost(g: &Game) -> bool {
        g.s.outcome() == Some(Outcome::Win(g.them))
    }

    /// See CR 104.3b and CR 104.3e: a loss for a life total of 0 and one an effect says are each
    /// replaced, once, and two effects replace two losses.
    #[test]
    fn each_effect_replaces_one_loss_whatever_causes_it() {
        for first in [&END, &RUIN] {
            let mut g = game();
            resolves(&mut g, &REVERSAL);
            resolves(&mut g, &REVERSAL);
            resolves(&mut g, first);
            g.decide();
            assert_eq!((life(&g), hand(&g)), (1, 7));
            resolves(&mut g, &END);
            g.decide();
            assert_eq!((life(&g), hand(&g)), (1, 14));
            assert!(!g.s.has_next_losses());
            resolves(&mut g, &END);
            assert!(lost(&g));
        }
    }

    /// Ten poison counters are still there after the loss is replaced, so the player loses at the next
    /// check (see CR 704.5c).
    #[test]
    fn a_loss_for_poison_is_replaced_and_comes_again() {
        let mut g = game();
        resolves(&mut g, &REVERSAL);
        resolves(&mut g, &VENOM);
        crate::facade::next(&mut g.s, &g.t, &mut g.x, &mut crate::facade::Replay);
        assert_eq!((life(&g), hand(&g)), (1, 7));
        assert!(lost(&g));
    }

    /// See CR 101.2: a player who can't lose has no loss to replace, so the effect goes on waiting. It
    /// ends with the turn.
    #[test]
    fn it_waits_while_the_player_cannot_lose_and_ends_with_the_turn() {
        let mut g = game();
        g.give(g.me, ANGEL.name, Zone::Battlefield);
        resolves(&mut g, &REVERSAL);
        resolves(&mut g, &END);
        assert!(g.s.outcome().is_none());
        assert_eq!((life(&g), hand(&g)), (20, 0));
        assert!(g.s.has_next_losses());
        // Nobody has anything to do, so the game goes on to a later turn.
        g.decide();
        assert!(!g.s.has_next_losses());
    }

    /// See CR 704.3: a creature with lethal damage dies in the check that finds the loss, and its
    /// controller is not asked about it, since the effect moves no permanent.
    #[test]
    fn a_creature_dies_in_the_check_that_finds_the_loss() {
        let mut g = game();
        let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
        resolves(&mut g, &REVERSAL);
        resolves(&mut g, &CATACLYSM);
        assert_eq!(g.decide().prompt.purpose, Purpose::Priority);
        assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
        assert_eq!((life(&g), hand(&g)), (1, 7));
    }

    /// See CR 104.3a: a player who concedes leaves the game, and nothing replaces that.
    #[test]
    fn a_concession_is_not_replaced() {
        let mut g = game();
        resolves(&mut g, &REVERSAL);
        let me = g.me;
        concede(&mut g.s, &g.t, &mut g.x, me);
        assert!(lost(&g));
    }

    /// See CR 616.1: the player chooses between the effect and a permanent of theirs, and only the
    /// effect is used up.
    #[test]
    fn the_player_chooses_between_it_and_a_permanent() {
        for effect_first in [false, true] {
            let mut g = game();
            let mirror = g.give(g.me, MIRROR.name, Zone::Battlefield);
            let reversal = g.give(g.me, REVERSAL.name, Zone::Hand);
            g.pick(cast(reversal));
            g.pass_both();
            resolves(&mut g, &END);
            let d = g.decide();
            assert_eq!((d.prompt.purpose, d.len()), (Purpose::Replace, 2));
            g.pick(Opt::Object(if effect_first { reversal } else { mirror }));
            assert_eq!(life(&g), if effect_first { 1 } else { 5 });
            assert_eq!(g.s.has_next_losses(), !effect_first);
        }
    }
}

mod command_zone {
    use vellum_card::effect::build::{return_to_hand, target};
    use vellum_card::phrases::creature_you_control;
    use vellum_card::{Subject, TargetSpec, Trigger, TriggerEvent};

    use super::*;
    use crate::COMMANDER_FORMAT;
    use crate::facade::card::{Castings, FaceIx};
    use crate::facade::state::{State, TurnStep};
    use crate::facade::{
        Choice, GameTable, Large, Opt, Replay, Scratch, Step, apply, next, rederive,
    };

    /// "Whenever a creature you control dies or is put into the command zone, you gain 3 life."
    static MOURNER: CardDef = card(
        "Test Mourner",
        &[FREE
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::DiesOrPutIntoCommandZone,
                Subject::A(creature_you_control()),
            ))
            .effect(&gain_life(you(), 3))])],
    );
    static BOUNCE: CardDef = card(
        "Test Bounce",
        &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target()))])],
    );
    static CARDS: CardTable = CardTable::new(&[&LAND, &MOURNER, &BOUNCE]);
    const LIBRARY: &Decklist = &[(30, LAND.name), (4, BOUNCE.name)];

    /// A commander that goes to the command zone instead of its owner's hand was put there
    /// (see CR 903.9b), so the trigger sees it leave.
    #[test]
    fn a_commander_sent_to_the_command_zone_instead_of_a_hand_triggers_once() {
        let commanders: &[(u8, &str)] = &[(1, MOURNER.name)];
        let t = GameTable::with_commanders(
            COMMANDER_FORMAT,
            &CARDS,
            &[LIBRARY; 2],
            &[commanders; 2],
            &[],
        )
        .unwrap();
        let mut s = State::<Large>::deal(&t, 11, Profile::EXACT).unwrap();
        let mut x = Scratch::new();
        // Answers the open decision with `want` where it is offered, else with its first option.
        let mut answer = |s: &mut State<Large>, want: Option<Opt<Large>>| {
            let d = match next(s, &t, &mut x, &mut Replay) {
                Step::Decide(d) => d,
                Step::Over(o) => panic!("the game ended: {o:?}"),
            };
            let choice = (0..d.len() as u16)
                .map(Choice)
                .find(|&c| want.is_some() && d.candidates.option(c) == want);
            apply(s, &t, &mut x, &mut Replay, choice.unwrap_or(Choice(0)));
        };
        while s.turn().step() != TurnStep::PrecombatMain {
            answer(&mut s, Some(Opt::Pass));
        }
        let me = s.turn().starting_player();
        let mourner = crate::fixture_slots(s.commanders_of(me))
            .next()
            .expect("a commander");
        let bounce = crate::fixture_slots(s.zone(ZoneKey::Of(me, Zone::Hand)))
            .chain(s.library(me).iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == BOUNCE.name)
            .expect("a bounce spell");
        s.board().place(mourner, Zone::Battlefield).unwrap();
        s.board().place(bounce, Zone::Hand).unwrap();
        rederive(&mut s, &t).unwrap();
        let life = s.player(me).life();
        answer(
            &mut s,
            Some(Opt::Cast {
                slot: bounce,
                face: FaceIx::FRONT,
                costs: Castings::NONE,
            }),
        );
        for _ in 0..12 {
            answer(&mut s, Some(Opt::Yes));
        }
        assert_eq!(s.object(mourner).zone(), Zone::Command);
        assert_eq!(s.player(me).life(), life + 3);
    }
}

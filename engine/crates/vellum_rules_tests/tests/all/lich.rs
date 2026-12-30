//! Life gained that has a player draw cards instead ([`vellum_card::Rewrite::DrawInstead`]), where
//! something else replaces the draws, with test-only cards. The other parts of what Nefarious Lich says
//! are scenarios of its card file. And a loss of the game that is replaced the next time this turn
//! ([`vellum_card::NextTime::LoseGame`]).

use vellum_card::effect::build::{gain_life, you};
use vellum_card::prelude::card;
use vellum_card::{Players, Replacement};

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

static CARDS: CardTable = CardTable::new(&[&LAND, &LICH, &WORSHIP, &GAIN]);
const DECK: &Decklist = &[
    (40, "Test Land"),
    (4, "Test Lich"),
    (4, "Test Worship"),
    (4, "Test Gain"),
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

mod next_loss {
    use vellum_card::effect::build::{
        add_player_counters, draw, lose_game, lose_life, permanents, sequence, set_life,
    };
    use vellum_card::{
        Amount, CounterKind, Effect, Filter, Governed, KeywordEffect, NextTime, PlayerRules,
        Purpose, Recipients, RuleChange, When,
    };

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

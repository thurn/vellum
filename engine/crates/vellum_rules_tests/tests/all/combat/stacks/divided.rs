//! Rules that count the tokens of a stack that blocks: the player who protects them divides the
//! damage of the attacker among them, and a cost to block is paid for each (see CR 509.1d, see
//! CR 510.1c, see CR 702.22j).

use super::*;
use vellum_card::Assigns;
use vellum_card::effect::build::permanents;
use vellum_card::phrases::assigns_combat_damage;
use vellum_kernel::Number as _;

static TOKENS: [&CardDef; 2] = [&KNIGHT_TOKEN, &WOLF];

const fn enchantment(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        tokens: &TOKENS,
        ..vellum_card::card(name, faces)
    }
}

/// "Rather than the attacking player, you assign the combat damage of each creature attacking you."
static FORMATION_RULE: RuleChange = assigns_combat_damage(
    permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AttackingPlayer(&Players::You),
    ])),
    Assigns::DividedByYou,
);
static FORMATION: CardDef = enchantment(
    "Test Formation",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&FORMATION_RULE)])],
);

/// "Creatures can't block unless their controller pays {1} for each of those creatures."
static TOLL_RULE: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::BlockCost(ManaCost::generic(1)),
    when: When::AsUsual,
};
static TOLL: CardDef = enchantment(
    "Test Toll",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&TOLL_RULE)])],
);

/// A 2/2 with "bands with other creatures", where a printed card names a narrower quality.
static WOLF: CardDef = vellum_card::card(
    "Wolf Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::bands_with_other(&Filter::Types(Types::CREATURE))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &FORMATION, &TOLL, &BRUTE, &owing::PROWLER]);
static BRUTE: CardDef = vellum_card::card(
    "Test Brute",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(4, 4)],
);
const CARDS_HELD: &Decklist = &[
    (40, "Plains"),
    (4, "Test Formation"),
    (4, "Test Toll"),
    (4, "Test Brute"),
    (4, "Prowler"),
];

/// Attacks with `attacker` and goes on to the declaration of blockers.
fn attack(g: &mut LargeGame, attacker: LargeSlot) {
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(attacker));
    g.finish_attackers();
    while let Step::Decide(d) = g.step()
        && d.kind != DecisionKind::Blocker
    {
        assert_eq!(d.kind, DecisionKind::Priority);
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
}

/// Who divides the 4 damage of a creature that a stack of three of the token `blocker` blocks, and
/// how many tokens survive if that player gives all of it to the first token they are asked about.
/// Nobody is asked where its controller deals it as they would want to.
fn division(
    blocker: &'static CardDef,
    formation: bool,
) -> (Option<crate::facade::ids::Seat>, LargeGame, u64) {
    let mut g = LargeGame::with(&CARDS, CARDS_HELD, 3);
    let (a, defender) = (g.attacker, g.defender());
    if formation {
        g.put_card(defender, FORMATION.name);
    }
    let brute = g.put_card(a, BRUTE.name);
    let stack = g.put_token_stack(defender, blocker, 3);
    attack(&mut g, brute);
    // Tokens that block alike are one stack again once the game runs out of room for tokens.
    let blockers = g.s.permanent_at(stack).unwrap();
    let attacker = g.s.permanent_at(brute).unwrap();
    g.s.declare_blocker(blockers);
    g.s.block(blockers, attacker).unwrap();
    let mut asked = None;
    while let Step::Decide(d) = g.step()
        && g.s.turn().step() < TurnStep::PostcombatMain
    {
        let choice = if d.kind == DecisionKind::DamageDivision {
            asked = Some(d.decider);
            let all = LargeGame::options(&d)
                .into_iter()
                .position(|opt| matches!(opt, Opt::Number(n) if n.to_i64() == 4));
            all.expect("all the damage may go to one token")
        } else {
            0
        };
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(choice as u16));
    }
    let left = g.s.zone(vellum_kernel::state::ZoneKey::Of(
        defender,
        Zone::Battlefield,
    ));
    let left = left.filter(|slot| g.s.definition_name(&g.t, slot) == blocker.name);
    let left = g.s.each_token(left).count();
    (asked, g, left)
}

#[test]
fn a_player_who_assigns_the_attackers_damage_gives_it_to_one_token_of_a_stack() {
    let (asked, g, left) = division(&KNIGHT_TOKEN, true);
    assert_eq!((asked, left), (Some(g.defender()), 2));
    // The attacker's controller kills two of them.
    let (asked, _, left) = division(&KNIGHT_TOKEN, false);
    assert_eq!((asked, left), (None, 1));
}

/// Two tokens that each have "bands with other" block together, so their controller divides the
/// damage dealt to them, also where they share a slot.
#[test]
fn the_tokens_of_a_stack_band_with_each_other_as_they_block() {
    let (asked, g, left) = division(&WOLF, false);
    assert_eq!((asked, left), (Some(g.defender()), 2));
}

/// Menace asks for two blockers, which a stack of three has, and each costs {1}.
#[test]
fn a_cost_to_block_is_paid_for_each_token_of_a_stack() {
    for (lands, blocks) in [(1, false), (2, true)] {
        let mut g = LargeGame::with(&CARDS, CARDS_HELD, 3);
        let (a, defender) = (g.attacker, g.defender());
        g.put_card(a, TOLL.name);
        let prowler = g.put_card(a, owing::PROWLER.name);
        let stack = g.put_token_stack(defender, &KNIGHT_TOKEN, 3);
        for _ in 0..lands {
            g.put_card(defender, "Plains");
        }
        g.pass_to_attackers();
        g.pick(DecisionKind::Attacker, Opt::attack(prowler));
        g.finish_attackers();
        let mut offered = false;
        while let Step::Decide(d) = g.step()
            && g.s.turn().step() < TurnStep::CombatDamage
            && d.kind != DecisionKind::BlockTarget
        {
            offered = LargeGame::options(&d).contains(&Opt::Block(stack));
            if offered {
                break;
            }
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
        assert_eq!(offered, blocks, "with {lands} lands");
    }
}

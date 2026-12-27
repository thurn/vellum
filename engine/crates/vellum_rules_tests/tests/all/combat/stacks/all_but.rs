//! "If a source would deal damage to you, prevent all but 1 of that damage" with a stack of tokens:
//! each token is a source, so each deals 1 ([CR 615.1]).
//!
//! [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151

use vellum_kernel::Number as _;
use vellum_kernel::state::{
    Continuous, Duration, Shield, ShieldFilter, ShieldLimit, ShieldScope, Subject as Affected,
};

use super::*;

pub(super) static WARD: CardDef = CardDef {
    name: "Test Ward",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::prevents_all_but(
            &DamageMatch {
                to: Some(Recipients::Players(Players::You)),
                ..DamageMatch::ANY
            },
            1,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An emblem with the ability of [`WARD`].
pub(super) static WARD_EMBLEM: CardDef = CardDef {
    name: "Test Ward Emblem",
    shape: Shape::Single,
    faces: &[Face {
        abilities: WARD.faces[0].abilities,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "When this enchantment enters, you get" the emblem.
pub(super) static WARD_GIVER: CardDef = CardDef {
    name: "Test Ward Giver",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&vellum_card::Trigger::ENTERS).effect(
            &vellum_card::effect::build::get_emblem(Players::You, &WARD_EMBLEM),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&WARD_EMBLEM],
};

/// A shield of the defending player that prevents the next 3 damage.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shielded {
    No,
    /// Made by an object on the battlefield.
    Shown,
    /// Made by a card that is in a library now.
    Hidden,
}

/// The life of a player with [`WARD`] and `shielded` attacked by a stack of five 2/2 tokens, who
/// applies [`WARD`] first when asked.
fn after_five_knights(shielded: Shielded) -> i64 {
    with_ward(shielded, |g, defender| g.put_card(defender, WARD.name))
}

/// [`after_five_knights`] where `put` gives the player the ability, and says what has it.
fn with_ward(
    shielded: Shielded,
    put: fn(&mut LargeGame, crate::facade::ids::Seat) -> LargeSlot,
) -> i64 {
    let mut g = LargeGame::new(1);
    let (attacker, defender) = (g.attacker, g.defender());
    let ward = put(&mut g, defender);
    let stack = g.put_token_stack(attacker, &KNIGHT_TOKEN, 5);
    if shielded != Shielded::No {
        let from = if shielded == Shielded::Shown {
            stack
        } else {
            LargeSlot::all()
                .find(|&slot| g.s.object(slot).zone() == Zone::Library)
                .expect("a card in a library")
        };
        let shield = Shield {
            limit: ShieldLimit::Next(3),
            scope: ShieldScope::To,
            filter: ShieldFilter::Any,
        };
        let card = g.s.copiable(from).record(&g.t).0;
        let prevent = Continuous::Prevent(Affected::Player(defender), shield);
        g.s.start_effect(card, prevent, Duration::EndOfTurn)
            .unwrap();
    }
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    let mut asked = false;
    loop {
        let Step::Decide(d) = g.step() else {
            panic!("the game ended");
        };
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        if d.kind == DecisionKind::ChooseObject {
            asked = true;
            g.pick(DecisionKind::ChooseObject, Opt::Object(ward));
        } else {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
    }
    assert_eq!(asked, shielded == Shielded::Shown);
    g.s.player(defender).life().to_i64()
}

#[test]
fn each_token_of_a_stack_deals_1_damage() {
    assert_eq!(after_five_knights(Shielded::No), 15);
}

/// The damage of the whole stack is replaced at once beside a shield: 5 of the 10 damage is left, and
/// the shield prevents 3 of it.
#[test]
fn a_stack_whose_damage_is_replaced_at_once_deals_1_for_each_token() {
    assert_eq!(after_five_knights(Shielded::Shown), 18);
}

/// A shield whose card is in no public zone can't be offered, so it waits.
#[test]
fn a_shield_that_cannot_be_shown_prevents_what_is_left() {
    assert_eq!(after_five_knights(Shielded::Hidden), 18);
}

/// The slot of the emblem [`WARD_EMBLEM`] that `player` gets.
fn give_emblem(g: &mut LargeGame, player: crate::facade::ids::Seat) -> LargeSlot {
    let emblem: LargeCardIx = g.t.index_named(WARD_EMBLEM.name).unwrap();
    g.s.add_emblem(player, emblem).unwrap();
    g.s.emblem_object(player, 0).unwrap().slot
}

/// An emblem says it from the command zone ([CR 114.4]), of a stack of tokens as a permanent does,
/// and is offered beside a shield.
///
/// [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
#[test]
fn an_emblem_leaves_1_damage_of_each_token_of_a_stack() {
    assert_eq!(with_ward(Shielded::No, give_emblem), 15);
    assert_eq!(with_ward(Shielded::Shown, give_emblem), 18);
}

/// Only the player with the emblem is protected, and two emblems prevent no more than one.
#[test]
fn two_emblems_leave_what_one_does() {
    let twice = |g: &mut LargeGame, player| {
        give_emblem(g, player);
        give_emblem(g, player)
    };
    assert_eq!(with_ward(Shielded::No, twice), 15);
    let attackers = |g: &mut LargeGame, _| give_emblem(g, g.attacker);
    assert_eq!(with_ward(Shielded::No, attackers), 10);
}

/// A game in which nobody can get such an emblem looks for none as damage is dealt.
#[test]
fn only_a_game_with_such_an_emblem_has_the_capability() {
    use crate::facade::table::Capability;

    assert!(LargeGame::new(1).t.can(Capability::EmblemLimitsDamage));
    let deck: &Decklist = &[(40, "Plains"), (1, WARD.name)];
    let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).unwrap();
    assert!(!t.can(Capability::EmblemLimitsDamage));
}

//! An exchange of control for the source of a triggered ability, when that source is one token of
//! a stack of alike ones: only the token whose ability is resolving changes control.

use vellum_card::effect::build::{exchange_control, may};

use super::*;

/// "Whenever an opponent casts a spell, you may exchange control of this creature and that spell."
static TRADER_TOKEN: CardDef = creature_card!(
    "Test Trader Token",
    &[
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any)).effect(&may(
            you(),
            &exchange_control(Objects::This, Objects::TriggeredOn)
        ))
    ],
);

static TRADERS: CardDef = CardDef {
    tokens: &[&TRADER_TOKEN],
    ..ench_card!("Test Traders", &[])
};

static TRAVELER: CardDef = creature_card!("Test Traveler", &[]);

static TABLE: CardTable = CardTable::new(&[&LAND, &TRADERS, &TRAVELER]);

const DECK: &Decklist = &[(40, "Test Land"), (2, "Test Traders"), (2, "Test Traveler")];

/// Three tokens in one slot trigger three times on one spell. The first trigger exchanges one
/// token for it. The others then find the spell under their own controller, so nobody is asked and
/// nothing more changes control (see CR 701.12b).
#[test]
fn one_token_of_a_stack_is_exchanged_for_a_spell() {
    let (t, mut s) = large_game_of(&TABLE, DECK);
    let (p0, p1) = (Seat::P0, Seat::P1);
    create_tokens_via_rules(&t, &mut s, p1, &TRADER_TOKEN, 3);
    let spell = put_card(&t, &mut s, p0, &TRAVELER, Zone::Hand);
    let d = decide_priority(&t, &mut s);
    choose(
        &t,
        &mut s,
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell),
    );
    let mut asked = 0;
    loop {
        let d = decide(&t, &mut s);
        if s.stack().is_empty() && s.triggers().is_empty() {
            break;
        }
        let yes = options(&d).any(|opt| opt == Opt::Yes);
        asked += u32::from(yes);
        let answer = if yes { Opt::Yes } else { Opt::Pass };
        choose(&t, &mut s, &d, |opt| opt == answer);
    }
    assert_eq!(asked, 1);
    let tokens = |player| -> u64 {
        (s.battlefield().iter())
            .filter(|&&slot| slot != spell && s.controller(slot) == player)
            .map(|&slot| s.multiplicity(slot))
            .sum()
    };
    assert_eq!([tokens(p0), tokens(p1)], [1, 2]);
    assert_eq!(s.object(spell).zone(), Zone::Battlefield);
    assert_eq!(s.controller(spell), p1);
}

//! Prices with a choice in them: mana or life, this permanent with mana, and mana for each
//! object chosen (see CR 118.12, CR 118.3 and CR 119.4).

use vellum_card::effect::build::{
    choose_payable, destroy, for_each_player, gain_life, if_then, if_you_do, may_pay_cost,
    permanents_controlled_by, sequence, that_player, those,
};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostAction, CostPart, Face, Filter, ManaCost, ObjectAbility,
    Players, Prompt, Purpose, Types,
};

use super::{BEAR, LAND};
use crate::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const MANA_OR_LIFE: [Cost; 2] = [
    Cost::mana(ManaCost::generic(1)),
    Cost::part(&CostPart::Life(2)),
];
const EACH: ManaCost = ManaCost::generic(2);

/// "{0}: Each opponent may pay {1} or 2 life. If they do, you gain 3 life.", "{0}: You may
/// sacrifice this and pay {1}. If you do, you gain 3 life." and "{0}: Choose any number of
/// creatures you control and pay {2} for each. If you do, destroy them."
static DEVICE: CardDef = vellum_card::card(
    "Test Price Device",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE).effect(&for_each_player(
            Players::EachOpponent,
            &sequence(&[
                may_pay_cost(
                    that_player(),
                    Cost::of_parts(&[CostPart::OneOf(&MANA_OR_LIFE)]),
                ),
                if_then(if_you_do(), &gain_life(Players::You, 3)),
            ]),
        )),
        Ability::activated(Cost::NONE).effect(&sequence(&[
            may_pay_cost(
                Players::You,
                Cost::of(
                    ManaCost::generic(1),
                    &[CostPart::This(CostAction::Sacrifice)],
                ),
            ),
            if_then(if_you_do(), &gain_life(Players::You, 3)),
        ])),
        Ability::activated(Cost::NONE).effect(&sequence(&[
            choose_payable(
                Players::You,
                permanents_controlled_by(&Players::You, Filter::Types(Types::CREATURE)),
                &EACH,
                Prompt::new(Purpose::Choose),
            ),
            may_pay_cost(
                Players::You,
                Cost::part(&CostPart::GenericFor(&Amount::Times(2, &Amount::ThatMany))),
            ),
            if_then(if_you_do(), &destroy(those())),
        ])),
    ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DEVICE, &BEAR]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Price Device"),
    (4, "Test Bear"),
];

/// The device with `lands` lands and `bears` bears, its ability `index` about to resolve.
fn resolve(lands: usize, bears: usize, index: u8) -> (Game, Slot, Vec<Slot>) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let device = game.give(game.me, DEVICE.name, Zone::Battlefield);
    for _ in 0..lands {
        game.give(game.me, LAND.name, Zone::Battlefield);
    }
    let bears = (0..bears)
        .map(|_| game.give(game.me, BEAR.name, Zone::Battlefield))
        .collect();
    game.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(index),
    });
    game.pass_both();
    (game, device, bears)
}

#[test]
fn life_is_a_price_only_for_a_player_who_has_that_much() {
    for (life, asked) in [(1, false), (2, true)] {
        let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
        let device = game.give(game.me, DEVICE.name, Zone::Battlefield);
        game.s.board().set_life(game.them, life);
        game.pick(Opt::Activate {
            slot: device,
            ability: ObjectAbility::own(0),
        });
        game.pass_both();
        let d = game.current();
        assert_eq!(d.kind == DecisionKind::Mode, asked, "{d:?}");
        if asked {
            assert_eq!(d.player, game.them);
            game.pick(Opt::Number(1));
            assert_eq!(game.s.player(game.them).life(), 0);
        }
    }
}

#[test]
fn a_permanent_and_mana_are_paid_both_or_neither() {
    let (mut game, device, _) = resolve(0, 0, 1);
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(game.s.object(device).zone(), Zone::Battlefield);

    let (mut game, device, _) = resolve(1, 0, 1);
    game.pick(Opt::Yes);
    assert_eq!(game.s.object(device).zone(), Zone::Graveyard);
    assert_eq!(game.s.player(game.me).life(), 23);
}

#[test]
fn no_more_objects_are_chosen_than_their_price_can_be_paid_for() {
    let (mut game, _, bears) = resolve(3, 2, 2);
    // Like bears are offered as one of them.
    let d = game.current();
    let picked = *bears
        .iter()
        .find(|&&bear| {
            (0..d.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(Opt::Object(bear)))
        })
        .expect("a bear is offered");
    game.pick(Opt::Object(picked));
    // Three lands pay for one bear and not two, so the second is not offered.
    let d = game.current();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.prompt.cost, EACH);
    game.pick(Opt::Yes);
    let left = bears
        .iter()
        .filter(|&&bear| game.s.object(bear).zone() == Zone::Battlefield);
    assert_eq!(left.count(), 1);

    let (mut game, _, bears) = resolve(1, 1, 2);
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(game.s.object(bears[0]).zone(), Zone::Battlefield);
}

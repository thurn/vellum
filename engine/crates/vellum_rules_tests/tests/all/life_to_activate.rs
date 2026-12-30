//! What an ability reads of a payment or an instruction before it: the life paid to activate the
//! ability it triggered on ([`PaidAmount::LifePaidToActivate`]), and every token its own resolution
//! has created ([`Objects::CreatedThisWay`]), with test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Decklist, Opt, Profile, Scratch};

/// "Pay 3 life: You gain 1 life." and "{0}: You gain 1 life."
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::part(&CostPart::Life(3))).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::mana(ManaCost::NONE)).effect(&gain_life(you(), 1)),
    ])],
);
/// "Whenever you activate an ability that isn't a mana ability, if life was paid to activate it,
/// draw that many cards."
static LEDGER: CardDef = card(
    "Test Ledger",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::activates(Players::You))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::LifePaidToActivate(Objects::TriggeredOn)),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Paid(PaidAmount::LifePaidToActivate(Objects::TriggeredOn)),
            })])],
);
static IMP: CardDef = card(
    "Test Imp Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);
static OGRE: CardDef = card(
    "Test Ogre Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(3, 3)],
);
/// "Create an Imp." For free.
static SUMMON: CardDef = card(
    "Test Summon",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&create_tokens(you(), &IMP, 1))])],
)
.creating(&[&IMP]);
/// "Create an Imp, then two Ogres. Sacrifice all tokens created this way." For free.
static BRIEF: CardDef = card(
    "Test Brief",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &IMP, 1),
            create_tokens(you(), &OGRE, 2),
            gain_life(you(), 1),
            sacrifice(Objects::CreatedThisWay),
        ]))])],
)
.creating(&[&IMP, &OGRE]);

static CARDS: CardTable = CardTable::new(&[&LAND, &ALTAR, &LEDGER, &SUMMON, &BRIEF]);
const DECK: &Decklist = &[
    (40, LAND.name),
    (5, ALTAR.name),
    (5, LEDGER.name),
    (5, SUMMON.name),
    (5, BRIEF.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn activate(g: &mut Game, slot: Slot, ability: u8) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    });
}

fn hand(g: &Game) -> u32 {
    g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count()
}

#[test]
fn an_ability_reads_the_life_paid_for_the_activation_it_triggered_on() {
    let mut g = game();
    let altar = g.give(g.me, ALTAR.name, Zone::Battlefield);
    g.give(g.me, LEDGER.name, Zone::Battlefield);
    let before = hand(&g);
    // No life was paid, so nothing triggers.
    activate(&mut g, altar, 1);
    assert_eq!(g.s.stack().len(), 1);
    activate(&mut g, altar, 0);
    assert_eq!(g.s.stack().len(), 3);
    // The source has left by the time the ability resolves.
    let mut x = Scratch::new();
    event::move_one(
        &mut g.s,
        &g.t,
        &mut x.events,
        altar,
        Zone::Graveyard,
        Reason::Effect,
    )
    .unwrap();
    g.pass_both();
    assert_eq!(hand(&g), before + 3);
}

#[test]
fn tokens_created_this_way_are_those_of_every_instruction_of_the_resolution() {
    let mut g = game();
    let tokens = |g: &Game| {
        (g.s.in_zone(Zone::Battlefield))
            .filter(|slot| g.s.object(slot).is_token_permanent())
            .count()
    };
    let summon = g.give(g.me, SUMMON.name, Zone::Hand);
    g.pick(cast(summon));
    g.pass_both();
    assert_eq!(tokens(&g), 1);
    let brief = g.give(g.me, BRIEF.name, Zone::Hand);
    g.pick(cast(brief));
    g.pass_both();
    // The Imp from before stays, and the three of this spell are gone.
    assert_eq!(tokens(&g), 1);
}

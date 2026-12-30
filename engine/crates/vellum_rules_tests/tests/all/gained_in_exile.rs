//! Abilities that an effect gives a card in exile, and an offer to cast it for less, with
//! test-only cards: "Exile a card from your hand with two refine counters on it. It gains "At the
//! beginning of your upkeep, remove a refine counter from this card" and "When the last refine
//! counter is removed from this card, you may cast it. It costs {4} less to cast this way."".

use vellum_card::definition::card;
use vellum_card::effect::build::{
    add_counters, cards_in, exile, gain_life, may_cast_on, remove_counters, sequence, this, those,
    you,
};
use vellum_card::effect::gain_in_exile;
use vellum_card::{
    Ability, CardDef, CastTerms, CounterKind, Effect, Face, FaceDownEffect, Filter, KeywordEffect,
    NextSpellEffect, Players, Subject, Trigger, TriggerEvent, Types, Zone as CardZone, ZoneSet,
    mana,
};

use super::cast::{Game, ISLAND, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};

/// The cards of a hand, all exiled together, each of which gains both abilities.
static REFINER: CardDef = card(
    "Exile Refiner",
    &[Face {
        cost: mana("{0}"),
        abilities: &[Ability::spell().effect(&sequence(&[
            exile(cards_in(CardZone::Hand, &Players::You, Filter::Any)),
            add_counters(those(), CounterKind::Refine, 2),
            Effect::Keyword(&const { gain_in_exile(those(), 0) }),
            Effect::Keyword(&const { gain_in_exile(those(), 1) }),
        ]))],
        grants: &[
            Ability::triggered(&Trigger::step(vellum_card::TurnStep::Upkeep, Players::You))
                .in_zones(ZoneSet::EXILE)
                .effect(&remove_counters(this(), CounterKind::Refine, 1)),
            Ability::triggered(&Trigger::of(
                TriggerEvent::LastCounterRemoved(CounterKind::Refine),
                Subject::This,
            ))
            .in_zones(ZoneSet::EXILE)
            .effect(&may_cast_on(
                you(),
                this(),
                &const { CastTerms::PLAIN.costing_less(4) },
            )),
        ],
        ..INSTANT
    }],
);
/// "You gain 1 life." for {5}{U}, a sorcery.
static BALM: CardDef = card(
    "Exile Balm",
    &[Face {
        cost: mana("{5}{U}"),
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..INSTANT
    }],
);
/// "The next spell you cast this turn costs {4} less to cast." for {0}.
static DISCOUNT: CardDef = card(
    "Exile Discount",
    &[Face {
        cost: mana("{0}"),
        abilities: &[
            Ability::spell().effect(&Effect::Keyword(&KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellCostsLess(Players::You, 4),
            ))),
        ],
        ..INSTANT
    }],
);

static CARDS: CardTable = CardTable::new(&[&ISLAND, &REFINER, &BALM, &DISCOUNT]);
const DECK: &Decklist = &[
    (30, ISLAND.name),
    (4, REFINER.name),
    (4, BALM.name),
    (4, DISCOUNT.name),
];

fn refine(g: &Game, slot: Slot) -> i64 {
    vellum_kernel::Number::to_i64(g.s.counters_of(slot, CounterKind::Refine))
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

/// Casts `spell` for nothing and lets it resolve.
fn play(g: &mut Game, spell: Slot) {
    g.pick(cast(spell));
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

/// Plays on, passing every decision but an offer to cast, until one is made or turn `last` ends.
fn until_offered(g: &mut Game, last: u16) -> bool {
    while g.s.turn().number() <= last {
        if g.decide().kind == DecisionKind::CastOffer {
            return true;
        }
        g.choose(Choice(0));
    }
    false
}

/// A game in which the starting player exiled a [`BALM`] with the [`REFINER`], controlling
/// `islands` Islands.
fn refined(islands: usize) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for _ in 0..islands {
        g.give(me, ISLAND.name, Zone::Battlefield);
    }
    let refiner = g.give(me, REFINER.name, Zone::Hand);
    let balm = g.give(me, BALM.name, Zone::Hand);
    play(&mut g, refiner);
    assert_eq!(g.s.object(balm).zone(), Zone::Exile);
    assert_eq!(refine(&g, balm), 2);
    (g, balm)
}

/// {5}{U} less {4} is {1}{U}: two Islands pay for the sorcery in the upkeep, where the card's own
/// type would not let it be cast, and one Island does not.
#[test]
fn the_last_counter_offers_the_card_for_less() {
    let (mut g, balm) = refined(2);
    let turn = g.s.turn().number();
    assert!(until_offered(&mut g, turn + 5));
    assert_eq!(g.s.turn().active(), g.me);
    assert_eq!(g.s.turn().step(), TurnStep::Upkeep);
    assert_eq!(refine(&g, balm), 0);
    let before = life(&g);
    g.pick(cast(balm));
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert_eq!(life(&g), before + 1);
    assert_eq!(g.s.object(balm).zone(), Zone::Graveyard);
    let tapped = |slot: &&Slot| g.s.object(**slot).is_tapped();
    assert_eq!(g.s.battlefield().iter().filter(tapped).count(), 2);

    let (mut g, balm) = refined(1);
    // One Island pays for {U} alone, so the offer has no cast to make.
    let offered = until_offered(&mut g, turn + 5);
    assert!(!offered || index_of(&g.current(), cast(balm)).is_none());
}

/// A player who declines keeps no lower cost, and another effect's lower cost for the next spell
/// is still there. The card stays in exile and is offered no more.
#[test]
fn a_declined_offer_takes_its_own_reduction_back() {
    let (mut g, balm) = refined(2);
    let me = g.me;
    let turn = g.s.turn().number();
    assert!(until_offered(&mut g, turn + 5));
    g.pick(Opt::Pass);
    let discount = g.give(me, DISCOUNT.name, Zone::Hand);
    let other = g.give(me, BALM.name, Zone::Hand);
    g.main(me);
    assert!(
        !g.offers_cast(other),
        "two Islands don't pay for {{5}}{{U}}"
    );
    play(&mut g, discount);
    assert!(g.offers_cast(other));
    let turn = g.s.turn().number();
    assert!(!until_offered(&mut g, turn + 5));
    assert_eq!(g.s.object(balm).zone(), Zone::Exile);
}

/// The abilities end as the card leaves exile, for it is a new object then (see CR 400.7).
#[test]
fn a_card_that_leaves_exile_has_them_no_more() {
    let (mut g, balm) = refined(2);
    assert!(g.s.card_grant(&g.t, balm, 1).is_some());
    let turn = g.s.turn().number();
    assert!(until_offered(&mut g, turn + 5));
    g.pick(cast(balm));
    while !g.s.stack().is_empty() {
        g.decide();
        g.choose(Choice(0));
    }
    assert!(g.s.card_grant(&g.t, balm, 0).is_none());
}

/// Two cards with the same face are known to their owner. Only the one the owner may
/// look at in exile can be cast as a sorcery (see CR 406.3b).
#[test]
fn remembering_a_card_does_not_allow_casting_it_as_a_spell_of_a_kind() {
    use vellum_card::Objects;

    static OFFER: CardDef = card(
        "Test Offer",
        &[INSTANT
            .cost(mana("{0}"))
            .abilities(&[Ability::spell().effect(&may_cast_on(
                you(),
                Objects::All {
                    zone: CardZone::Exile,
                    filter: Filter::Owned(&you()),
                },
                &CastTerms::FREE.spells(&Filter::Types(Types::SORCERY)),
            ))])],
    );
    static HIDE: CardDef =
        card(
            "Test Hide",
            &[INSTANT
                .cost(mana("{0}"))
                .abilities(&[Ability::spell().effect(&Effect::Keyword(
                    &KeywordEffect::FaceDown(FaceDownEffect::ExileFaceDownSeenBy {
                        cards: cards_in(CardZone::Hand, &you(), Filter::Any),
                        viewer: you(),
                    }),
                ))])],
        );
    static TABLE: CardTable = CardTable::new(&[&ISLAND, &BALM, &OFFER, &HIDE]);
    let mut g = Game::with(
        &TABLE,
        &[
            (30, ISLAND.name),
            (4, BALM.name),
            (1, OFFER.name),
            (1, HIDE.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    let remembered = g.give(me, BALM.name, Zone::Exile);
    g.s.turn_face_down_in_exile(remembered, crate::facade::PlayerSet::only(me), false);
    let seen = g.give(me, BALM.name, Zone::Hand);
    let hide = g.give(me, HIDE.name, Zone::Hand);
    play(&mut g, hide);
    assert!(g.s.knows(me, remembered) && g.s.knows(me, seen));
    let offer = g.give(me, OFFER.name, Zone::Hand);
    g.pick(cast(offer));
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::CastOffer);
    let offered = |slot| {
        (0..d.len()).any(|i| {
        matches!(d.candidates.option(Choice::at(i)), Some(Opt::Cast {slot: s, ..}) if slot == s)
    })
    };
    assert!(offered(seen));
    assert!(!offered(remembered));
}

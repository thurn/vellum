//! Mana that a restriction, a rider or an ability asks about, made by a permanent whose color words
//! something has changed (see CR 106.6 and see CR 612.1).

use vellum_card::{
    AbilityIx, AlsoPays, Amount, Colors, Effect, Filter, Keywords, ManaColor, ManaRestriction,
    ManaSet, Modification, Players, Rider, Trigger, Zone, ZoneSet, mana,
};

use super::{
    BLACK_SPELLS, CARDS, DARK, HYMN, MISTS, PALE, dye, game_with, leaves, mists, offered, refresh,
    spells,
};
use crate::LAND;
use crate::cast::{Game, cast};
use crate::events::resolve_all;
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::mana::{self as payments, Keyworded, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::{Bitboard, DecisionKind, Opt, Profile};

/// "{T}: Add {W}{W}", under a restriction or with a rider.
const fn two_white(restriction: &'static ManaRestriction) -> Ability {
    Ability::tap_for_mana(ManaSet::of(ManaColor::White, 2)).spent_only(restriction)
}

const ANYTHING: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

/// "{T}: Add {W}{W}. Spend this mana only to cast black spells or activate abilities of black
/// permanents."
pub(super) static CRYSTAL: CardDef = artifact!(
    "Test Black Crystal",
    &[two_white(&ManaRestriction {
        cast: BLACK_SPELLS,
        also: AlsoPays::AbilitiesOf(&BLACK_SPELLS),
        ..ANYTHING
    })]
);

/// "{T}: Add {W}{W}. If that mana is spent on a black spell, it gains haste."
pub(super) static HASTENER: CardDef = artifact!(
    "Test Black Hastener",
    &[two_white(&ManaRestriction {
        rider: Some(Rider::Gains {
            spells: BLACK_SPELLS,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
            duration: vellum_card::Duration::Indefinite,
        }),
        ..ANYTHING
    })]
);

/// "{T}: Add {W}{W}. Whenever you cast a black spell using mana produced by this artifact, you
/// gain 1 life."
pub(super) static FORGE: CardDef = artifact!(
    "Test Black Forge",
    &[
        two_white(&ManaRestriction {
            rider: Some(Rider::WheneverCast {
                spells: BLACK_SPELLS,
                ability: AbilityIx::new(1),
            }),
            ..ANYTHING
        }),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&GAIN_ONE),
    ]
);

const GAIN_ONE: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Fixed(1),
};

/// A game of `source`, which the first player controls, with the two spells in their hand.
fn mana_game(source: &CardDef) -> (Game, Slot, [Slot; 2]) {
    let mut g = game_with(source);
    let slot = g.give(g.me, source.name, Zone::Battlefield);
    let hand = spells(&mut g);
    refresh(&mut g);
    (g, slot, hand)
}

/// Taps the source in `slot` for {W}{W} at priority.
fn float(g: &mut Game, slot: Slot) {
    let permanent = g.s.permanent_at(slot).unwrap();
    let sink = &mut Sink::off();
    payments::activate(&mut g.s, &g.t, sink, permanent, ManaColor::White).unwrap();
}

/// Whether {1}{W} for an ability of the permanent in `slot` can be paid.
fn pays_for_ability(g: &Game, slot: Slot) -> bool {
    let paying = Paying::activating(&g.s, &g.t, slot, Keyworded::No);
    let none = Bitboard::EMPTY;
    payments::payable(&g.s, &g.t, g.me, mana("{1}{W}"), none, paying).unwrap()
}

/// "Spend this mana only to cast black spells" lets an untapped source pay for white ones while
/// "black" reads "white" on it.
#[test]
fn untapped_restricted_mana_reads_the_words_of_its_source() {
    let (mut g, crystal, hand) = mana_game(&CRYSTAL);
    assert_eq!(offered(&mut g, hand), [false, true]);
    let mists = mists(&mut g, Colors::WHITE);
    assert_eq!(offered(&mut g, hand), [true, false]);
    leaves(&mut g, mists);
    assert_eq!(offered(&mut g, hand), [false, true]);
    dye(&mut g, crystal, Colors::BLACK, Colors::WHITE);
    assert_eq!(offered(&mut g, hand), [true, false]);

    g.pick(cast(hand[0]));
    assert_eq!(g.s.object(hand[0]).zone(), Zone::Stack);
    assert!(g.s.object(crystal).is_tapped());
}

/// Mana in a pool keeps the words that its source had as it made the mana: neither a change that
/// begins afterwards nor the end of the one in force then moves them.
#[test]
fn restricted_mana_in_a_pool_keeps_the_words_it_was_made_with() {
    let (mut g, crystal, hand) = mana_game(&CRYSTAL);
    float(&mut g, crystal);
    mists(&mut g, Colors::WHITE);
    assert_eq!(offered(&mut g, hand), [false, true]);

    let deck = [&LAND, &MISTS, &PALE, &DARK, &HYMN, &CRYSTAL].map(|card| (10, card.name));
    let mut g = Game::with(&CARDS, &deck, Profile::EXACT);
    let crystal = g.give(g.me, CRYSTAL.name, Zone::Battlefield);
    let hand = spells(&mut g);
    let mists = mists(&mut g, Colors::WHITE);
    float(&mut g, crystal);
    leaves(&mut g, mists);
    assert_eq!(offered(&mut g, hand), [true, false]);
    // A spell that resolves empties the stack, with which the words of abilities are forgotten.
    let free = g.give(g.me, HYMN.name, Zone::Hand);
    g.pick(cast(free));
    g.pass_both();
    assert_eq!(offered(&mut g, hand), [true, false]);
    g.pick(cast(hand[0]));
    assert_eq!(g.s.object(hand[0]).zone(), Zone::Stack);
    assert!(g.s.player(g.me).remembered_mana().is_empty());
}

/// "Or activate abilities of black permanents" reads the same words.
#[test]
fn restricted_mana_for_abilities_reads_the_words_of_its_source() {
    for floats in [false, true] {
        let (mut g, crystal, _) = mana_game(&CRYSTAL);
        let pale = g.give(g.me, PALE.name, Zone::Battlefield);
        let dark = g.give(g.me, DARK.name, Zone::Battlefield);
        refresh(&mut g);
        assert_eq!([pale, dark].map(|c| pays_for_ability(&g, c)), [false, true]);
        let mists = mists(&mut g, Colors::WHITE);
        if floats {
            float(&mut g, crystal);
            leaves(&mut g, mists);
        }
        assert_eq!([pale, dark].map(|c| pays_for_ability(&g, c)), [true, false]);
    }
}

/// What mana does to "a black spell" it is spent on reads the words that the mana was made with.
#[test]
fn a_rider_reads_the_words_its_mana_was_made_with() {
    for (at, hastened) in [(0, true), (1, false)] {
        let (mut g, hastener, hand) = mana_game(&HASTENER);
        let mists = mists(&mut g, Colors::WHITE);
        float(&mut g, hastener);
        leaves(&mut g, mists);
        g.pick(cast(hand[at]));
        g.pass_both();
        assert_eq!(g.s.object(hand[at]).zone(), Zone::Battlefield);
        let keywords = g.s.derived(hand[at]).keywords;
        assert_eq!(keywords.contains(Keywords::HASTE), hastened);
    }
}

/// An ability that asks which spells its permanent's mana was spent on reads that permanent's
/// words, and a payment spends such mana first although lands could pay.
#[test]
fn an_ability_about_mana_spent_reads_the_words_of_its_permanent() {
    for (at, gained) in [(0, 1), (1, 0)] {
        let (mut g, _, hand) = mana_game(&FORGE);
        for _ in 0..2 {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        mists(&mut g, Colors::WHITE);
        let life = |g: &Game| vellum_kernel::Number::to_i64(g.s.player(g.me).life());
        let before = life(&g);
        g.pick(cast(hand[at]));
        if g.current().kind == DecisionKind::PaymentPlan {
            g.pick(Opt::Plan(0));
        }
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert_eq!(g.s.object(hand[at]).zone(), Zone::Battlefield);
        assert_eq!(life(&g) - before, gained);
    }
}

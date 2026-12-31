//! Mana left in the pool after manual and outlet payment sequences.

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Chosen, Cost, CostAction, CostPart, Filter, ManaSet, Measure, Players, Subject, Trigger,
};
use vellum_kernel::zone::Place;

use super::{
    ISLAND, OutcomeCheck, PETAL, RITE, ROCK, SAC_ARTIFACT, SAC_CREATURE, SELF_TAP, SPAWN, SPELL_2U,
    TAP_CREATURE, UNTAP_CREATURE, check_payment, every_sequence_casts,
};
use crate::cast::{Game, TREASURE, cast, index_of};
use crate::facade::card::{Ability, CardDef, Face, ManaColor, ManaCost, Types};
use crate::facade::ids::{Slot, SlotId as _};
use crate::facade::mana::{self, ManualOption, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{ManaPool, Zone};
use crate::facade::{
    Bitboard, CardTable, Choice, DecisionKind, Opt, Payment, Profile, Replay, Scratch,
};

/// "Whenever a player taps a land for mana, that player gains 1 life."
static MANA_LISTENER: CardDef = vellum_card::definition::card(
    "Test Mana Listener",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
            Subject::A(Filter::Types(Types::LAND)),
            Players::EachPlayer,
        ))
        .effect(&gain_life(you(), 1))])],
);

/// "Tap an untapped creature you control: Add one mana of any color.", a creature that may
/// tap itself.
static SELF_DRUMMER: CardDef = vellum_card::definition::card(
    "Test Self Drummer",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    measure: Measure::Count(1),
                    other: false,
                },
            )]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static MANUAL_CARDS: CardTable = CardTable::new(&[
    &ISLAND,
    &MANA_LISTENER,
    &PETAL,
    &RITE,
    &ROCK,
    &SAC_ARTIFACT,
    &SAC_CREATURE,
    &SELF_DRUMMER,
    &SELF_TAP,
    &SPAWN,
    &SPELL_2U,
    &TAP_CREATURE,
    &TREASURE,
    &UNTAP_CREATURE,
]);

/// Creates a Treasure token on `g.me`'s battlefield from the deck's Treasure definition.
fn create_treasure_token(g: &mut Game) -> Slot {
    let card =
        *g.s.library(g.me)
            .iter()
            .find(|&&slot| g.s.definition_name(&g.t, slot) == TREASURE.name)
            .expect("a Treasure definition in the deck");
    let what = g.s.copiable(card);
    let slot = Slot::pool()
        .find(|&slot| g.s.object(slot).zone() == Zone::Nowhere)
        .expect("a free slot for the Treasure token");
    g.s.make_token(&g.t, slot, g.me, what).unwrap();
    g.s.move_object(&mut Sink::off(), slot, Zone::Battlefield, Place::Top)
        .unwrap();
    g.s.board().set_sick(slot, false);
    slot
}

/// [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064): "From there, it can be used
/// to pay costs immediately, or it can stay in the player's mana pool as unspent mana."
/// An outlet in the deck enables a separate check before spending, even when the outlet
/// is still in the library. Exercise tap, self-sacrifice, and Treasure token sources with and
/// without that check.
#[test]
fn manual_payment_keeps_unspent_mana() {
    for outlet in [false, true] {
        let mut deck = vec![
            (12, ISLAND.name),
            (1, RITE.name),
            (1, SPAWN.name),
            (1, ROCK.name),
            (1, TREASURE.name),
        ];
        if outlet {
            deck.push((1, SAC_ARTIFACT.name));
        }
        let mut g = Game::with(&MANUAL_CARDS, &deck, Profile::EXACT);
        let p = g.me;
        g.give(p, RITE.name, Zone::Battlefield);
        let spawn = g.give(p, SPAWN.name, Zone::Battlefield);
        let rock = g.give(p, ROCK.name, Zone::Battlefield);
        let treasure = create_treasure_token(&mut g);
        g.give(p, ISLAND.name, Zone::Battlefield);
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();

        // Find all three sources with a generic cost, then try each against the different
        // amounts a caller may still owe. The Rite gives the Spawn a tap ability, so
        // its sacrifice is a separate activation that chooses its own color.
        let generic = vellum_card::mana("{1}");
        let options =
            mana::manual_options(&g.s, &g.t, p, generic, Bitboard::EMPTY, Paying::NOTHING).unwrap();
        let sacrifice = options
            .iter()
            .copied()
            .find(|opt| matches!(*opt, ManualOption::Activate { slot, .. } if slot == spawn))
            .expect("the Spawn can sacrifice itself for one colorless mana");
        let tap = ManualOption::Mana {
            slot: rock,
            color: ManaColor::Colorless,
        };
        let treasure_red = ManualOption::Mana {
            slot: treasure,
            color: ManaColor::Red,
        };
        assert!(options.as_slice().contains(&tap));
        assert!(options.as_slice().contains(&treasure_red));
        for (option, color, produced) in [
            (tap, ManaColor::Colorless, 2),
            (sacrifice, ManaColor::Colorless, 1),
            (treasure_red, ManaColor::Red, 1),
        ] {
            for (cost, spent) in [
                (vellum_card::mana("{U}"), None),
                (ManaCost::NONE, None),
                (generic, Some(color)),
            ] {
                let mut s = g.s;
                let result = mana::manual_pay(
                    &mut s,
                    &g.t,
                    &mut Sink::off(),
                    p,
                    cost,
                    option,
                    Paying::NOTHING,
                )
                .unwrap();
                let ctx = format!("outlet {outlet}, {option:?}, cost {cost:?}");
                let mut pool = ManaPool::default();
                pool[color] = produced - u8::from(spent.is_some());
                assert_eq!(s.player(p).mana(), pool, "{ctx}");
                let remaining = if spent.is_some() {
                    ManaCost::NONE
                } else {
                    cost
                };
                assert_eq!(result, (remaining, spent), "{ctx}");
            }
        }
    }
}

/// A Treasure token beside an artifact outlet and a two-mana rock: every payment mode casts a
/// `{2}{U}` spell with final pools that match `reference_outlet_outcome`, and mutating the
/// resulting pool to lose or invent one mana is rejected by the reference.
#[test]
#[allow(clippy::too_many_lines)]
fn treasure_token_and_outlet_final_pools_match_reference() {
    let deck = [
        (12, ISLAND.name),
        (1, SAC_ARTIFACT.name),
        (1, ROCK.name),
        (1, TREASURE.name),
        (1, SPELL_2U.name),
    ];
    let mut g = Game::with(&MANUAL_CARDS, &deck, Profile::EXACT);
    let p = g.me;
    g.give(p, SAC_ARTIFACT.name, Zone::Battlefield);
    g.give(p, ROCK.name, Zone::Battlefield);
    create_treasure_token(&mut g);
    let card = g.give(p, SPELL_2U.name, Zone::Hand);
    // Keep a land in hand so auto-pass stops at priority in the same main phase instead of
    // advancing to the next turn and untapping permanents.
    g.give(p, ISLAND.name, Zone::Hand);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();

    let before = g.s;
    let mana = vellum_card::mana("{2}{U}");
    let mut outcome = OutcomeCheck::new(&before, p, mana, Paying::NOTHING);
    for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
        let mut s = before;
        s.set_profile(Profile {
            payment,
            ..Profile::EXACT
        });
        let d = crate::decide(&g.t, &mut s);
        let cast = (0..d.len())
            .find(|&i| {
                matches!(d.candidates.option(Choice(i as u16)),
                    Some(Opt::Cast { slot, .. }) if slot == card)
            })
            .expect("the spell is offered");
        crate::facade::apply(
            &mut s,
            &g.t,
            &mut Scratch::new(),
            &mut Replay,
            Choice(cast as u16),
        );
        let mut leaves = 200;
        let ctx = format!("{payment:?}, Ironworks, Rock, Treasure token");
        every_sequence_casts(&g.t, &s, card, &ctx, &mut leaves, Some(&mut outcome));
    }
    assert!(
        !outcome.verified.is_empty(),
        "at least one final pool must be checked"
    );

    // Take a valid outcome (Rock tapped +2C, Treasure sacrificed +1U, {2}{U} paid, pool empty),
    // then verify the reference rejects both lost mana and extra mana.
    let mut valid_after = before;
    let d = crate::decide(&g.t, &mut valid_after);
    let cast = (0..d.len())
        .find(|&i| {
            matches!(d.candidates.option(Choice(i as u16)),
                Some(Opt::Cast { slot, .. }) if slot == card)
        })
        .expect("the spell is offered");
    crate::facade::apply(
        &mut valid_after,
        &g.t,
        &mut Scratch::new(),
        &mut Replay,
        Choice(cast as u16),
    );
    while crate::decide(&g.t, &mut valid_after).kind != crate::facade::DecisionKind::Priority {
        crate::facade::apply(
            &mut valid_after,
            &g.t,
            &mut Scratch::new(),
            &mut Replay,
            Choice(0),
        );
    }
    assert_eq!(
        crate::facade::reference::reference_outlet_outcome(
            &before,
            &valid_after,
            &g.t,
            p,
            mana,
            Paying::NOTHING,
        ),
        Some(true)
    );

    let mut extra_mana = valid_after;
    let mut pool = extra_mana.player(p).mana();
    pool[ManaColor::Colorless] += 1;
    extra_mana.board().set_mana(p, pool);
    assert_eq!(
        crate::facade::reference::reference_outlet_outcome(
            &before,
            &extra_mana,
            &g.t,
            p,
            mana,
            Paying::NOTHING,
        ),
        Some(false),
        "extra mana in the final pool must be rejected"
    );

    // Tap Rock (+2C) and sacrifice Rock to Ironworks (+2C) and Treasure (+1U) for {2}{U}
    // leaves {C}{C} unspent; losing one of those colorless mana must be rejected.
    let mut with_unspent = before;
    let rock = *with_unspent
        .battlefield()
        .iter()
        .find(|&&slot| with_unspent.definition_name(&g.t, slot) == ROCK.name)
        .unwrap();
    let treasure = *with_unspent
        .battlefield()
        .iter()
        .find(|&&slot| with_unspent.definition_name(&g.t, slot) == TREASURE.name)
        .unwrap();
    with_unspent.board().place(rock, Zone::Graveyard).unwrap();
    with_unspent
        .board()
        .place(treasure, Zone::Graveyard)
        .unwrap();
    let mut exact_left = ManaPool::default();
    exact_left[ManaColor::Colorless] = 2;
    with_unspent.board().set_mana(p, exact_left);
    assert_eq!(
        crate::facade::reference::reference_outlet_outcome(
            &before,
            &with_unspent,
            &g.t,
            p,
            mana,
            Paying::NOTHING,
        ),
        Some(true)
    );
    let mut lost_mana = with_unspent;
    let mut one_less = ManaPool::default();
    one_less[ManaColor::Colorless] = 1;
    lost_mana.board().set_mana(p, one_less);
    assert_eq!(
        crate::facade::reference::reference_outlet_outcome(
            &before,
            &lost_mana,
            &g.t,
            p,
            mana,
            Paying::NOTHING,
        ),
        Some(false),
        "losing one unspent mana must be rejected"
    );
}

/// Checks the settled tap-then-untap limitation in `mana::sources::can_untap`:
///
/// - The planner (`Funds::pays_for`, `mana::payable`) and `reference_outlets` never tap a
///   permanent for its own `{T}` ability and then untap it with `{Q}` in the same payment, nor
///   untap a tapped permanent with `{Q}` and then tap it for an outlet's cost.
/// - `reference_outlet_outcome` checks legal rules sequences, so it accepts a tap-then-untap
///   end state (spending `{2}`, tapping via Rite for `{G}` and untapping via `{Q}` for `{U}`
///   to pay `{G}{U}`) while still rejecting a state that loses mana.
#[test]
fn tap_then_untap_limitation_in_reference_outlets_vs_outcome() {
    // Untapped Scarecrow under Rite + {2} floating: tapping for {G} then paying {2},{Q} for {U}
    // would pay {G}{U} under CR 605.3a + CR 107.6, but the planner's settled limitation leaves
    // it out.
    let deck = [
        (12, ISLAND.name),
        (1, RITE.name),
        (1, UNTAP_CREATURE.name),
        (1, TAP_CREATURE.name),
    ];
    let mut g = Game::with(&MANUAL_CARDS, &deck, Profile::EXACT);
    let p = g.me;
    g.give(p, RITE.name, Zone::Battlefield);
    let scarecrow = g.give(p, UNTAP_CREATURE.name, Zone::Battlefield);
    let mut pool = ManaPool::default();
    pool[ManaColor::Colorless] = 2;
    g.s.board().set_mana(p, pool);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();

    check_payment(&g.s, &g.t, p, "{2}{G}", true);
    check_payment(&g.s, &g.t, p, "{G}{U}", false);

    // Legal tap-then-untap outcome: Scarecrow ends untapped, {2} spent, {G}{U} paid, pool empty.
    let before = g.s;
    let mut after = before;
    after.board().set_mana(p, ManaPool::default());
    assert_eq!(
        crate::facade::reference::reference_outlet_outcome(
            &before,
            &after,
            &g.t,
            p,
            vellum_card::mana("{G}{U}"),
            Paying::NOTHING,
        ),
        Some(true),
        "legal tap-then-untap sequence matches reference_outlet_outcome"
    );
    // Same board, paying only {G} from {2} + tap-then-untap leaves {U}; an empty pool lost {U}.
    assert_eq!(
        crate::facade::reference::reference_outlet_outcome(
            &before,
            &after,
            &g.t,
            p,
            vellum_card::mana("{G}"),
            Paying::NOTHING,
        ),
        Some(false),
        "losing mana in a tap-then-untap sequence is rejected"
    );

    // Tapped Scarecrow + untapped Drum + {2} floating: untapping Scarecrow with {2},{Q} for {G}
    // then tapping it with Drum for {U} would pay {G}{U}, which the planner also leaves out.
    let mut g2 = Game::with(&MANUAL_CARDS, &deck, Profile::EXACT);
    let p2 = g2.me;
    g2.give(p2, TAP_CREATURE.name, Zone::Battlefield);
    let scarecrow2 = g2.give(p2, UNTAP_CREATURE.name, Zone::Battlefield);
    g2.s.board().set_tapped(scarecrow2, true);
    let _ = scarecrow;
    g2.s.board().set_mana(p2, pool);
    crate::facade::continuous::layers::refresh(&mut g2.s, &g2.t, &mut Sink::off()).unwrap();

    check_payment(&g2.s, &g2.t, p2, "{G}", true);
    check_payment(&g2.s, &g2.t, p2, "{G}{U}", false);
}

/// Eight permanents that each make one mana of any color, beside two outlets, have more
/// positions than the reference visits, and none of them has colorless mana. The reference still
/// answers that {C} can't be paid, without visiting them: the search for that answer took
/// seconds at every decision of a random Commander game.
#[test]
fn the_reference_refuses_a_kind_of_mana_the_board_never_makes() {
    let deck = [(12, ISLAND.name), (8, PETAL.name), (2, SELF_TAP.name)];
    let mut g = Game::with(&MANUAL_CARDS, &deck, Profile::EXACT);
    let p = g.me;
    for _ in 0..8 {
        g.give(p, PETAL.name, Zone::Battlefield);
    }
    for _ in 0..2 {
        g.give(p, SELF_TAP.name, Zone::Battlefield);
    }
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    check_payment(&g.s, &g.t, p, "{C}", false);
    check_payment(&g.s, &g.t, p, "{1}{C}", false);
    check_payment(&g.s, &g.t, p, "{W}{U}{B}{R}{G}", true);
}

/// In a game where some ability listens for mana taps, an outlet keeps a row of itself before
/// its cost is paid. One that stays, as a creature does that taps itself for the cost, must
/// lose that row: a permanent has no last-known information.
#[test]
fn an_outlet_that_stays_keeps_no_last_known_row() {
    let deck = [
        (12, ISLAND.name),
        (1, SELF_DRUMMER.name),
        (1, SPELL_2U.name),
        (1, MANA_LISTENER.name),
        (1, ROCK.name),
    ];
    let mut g = Game::with(&MANUAL_CARDS, &deck, Profile::EXACT);
    let p = g.me;
    for _ in 0..4 {
        g.give(p, ISLAND.name, Zone::Battlefield);
    }
    // A second kind of source, so that paying the rest of the cost is still a question.
    g.give(p, ROCK.name, Zone::Battlefield);
    let drummer = g.give(p, SELF_DRUMMER.name, Zone::Battlefield);
    let spell = g.give(p, SPELL_2U.name, Zone::Hand);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    let start = index_of(&g.current(), cast(spell)).expect("the spell is offered");
    crate::facade::apply(&mut g.s, &g.t, &mut Scratch::new(), &mut Replay, start);
    let d = g.current();
    let activate = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(
                d.candidates.option(c),
                Some(Opt::Mana { slot, .. } | Opt::Activate { slot, .. }) if slot == drummer
            )
        })
        .expect("the creature's mana ability is offered");
    crate::facade::apply(&mut g.s, &g.t, &mut Scratch::new(), &mut Replay, activate);
    // Which creature to tap and which color to add, where it asks.
    for _ in 0..3 {
        if g.s.object(drummer).is_tapped() {
            break;
        }
        g.current();
        crate::facade::apply(&mut g.s, &g.t, &mut Scratch::new(), &mut Replay, Choice(0));
    }
    assert!(g.s.object(drummer).is_tapped());
    assert_ne!(
        g.current().kind,
        DecisionKind::Priority,
        "the payment goes on"
    );
    let row = g.s.last_known(g.s.object_ref(drummer));
    assert!(row.is_none(), "the creature stayed on the battlefield");
}

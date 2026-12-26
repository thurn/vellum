//! Tokens linked to the card that was exiled as they were created, with test-only cards: "Whenever
//! a nontoken creature you control dies, exile it. If you do, create two tokens that are copies of
//! it, except they have "When this token leaves the battlefield, put the exiled card into its
//! owner's graveyard."".

use vellum_card::definition::card;
use vellum_card::effect::build::{
    create_copies_arriving, creature, destroy, exile, exile_linked, exiled_with_this, if_then,
    if_you_do, nontoken, put_into_graveyard, return_to_hand, sequence, target, those,
    top_of_library, you, yours,
};
use vellum_card::{
    Ability, Amount, Arrival, CardDef, CopyChange, CopyException, Effect, ExceptIx, Face, Filter,
    GrantIx, KeywordEffect, Objects, Players, Subject, TargetSpec, Trigger, TriggerEvent, Types,
    Zone as CardZone, mana,
};

use super::cast::{Game, ISLAND, cast};
use crate::facade::ids::Slot;
use crate::facade::state::{Flag, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

const SHARED: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY
};

static FORGE: CardDef = card(
    "Link Forge",
    &[Face {
        cost: mana("{9}"),
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[creature(), yours(), nontoken()])),
        ))
        .effect(&sequence(&[
            exile(Objects::TriggeredOnIn(CardZone::Graveyard)),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_copies_arriving(
                        you(),
                        Objects::TriggeredOn,
                        Amount::Fixed(2),
                        Some(ExceptIx::new(0)),
                        &Arrival::NONE,
                    ),
                    Effect::Keyword(&KeywordEffect::LinkExiled {
                        cards: Objects::ExiledThisWay,
                        to: those(),
                    }),
                ]),
            ),
        ]))],
        grants: &[
            Ability::triggered(&Trigger::LEAVES).effect(&put_into_graveyard(exiled_with_this()))
        ],
        excepts: &[CopyException(&[CopyChange::Has(GrantIx::new(0))])],
        ..SHARED
    }],
);
static BEAR: CardDef = card(
    "Link Bear",
    &[Face {
        cost: mana("{2}"),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        ..SHARED
    }],
);
/// "When this creature enters, exile the top card of your library." and "When this creature leaves
/// the battlefield, return the exiled card to its owner's hand."
static KEEPER: CardDef = card(
    "Link Keeper",
    &[Face {
        cost: mana("{2}"),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::triggered(&Trigger::ENTERS)
                .effect(&exile_linked(top_of_library(&Players::You, 1))),
            Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
        ],
        ..SHARED
    }],
);
/// "Destroy target permanent." for {0}.
static BLAST: CardDef = card(
    "Link Blast",
    &[Face {
        cost: mana("{0}"),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&destroy(target()))],
        ..SHARED
    }],
);
static CARDS: CardTable = CardTable::new(&[&ISLAND, &FORGE, &BEAR, &KEEPER, &BLAST]);
const DECK: &Decklist = &[
    (30, ISLAND.name),
    (4, FORGE.name),
    (4, BEAR.name),
    (4, KEEPER.name),
    (10, BLAST.name),
];

/// Destroys the permanent in `slot` and lets what that triggers resolve.
fn blast(g: &mut Game, slot: Slot) {
    let blast = g.give(g.me, BLAST.name, Zone::Hand);
    g.pick(cast(blast));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(slot);
    }
    while g.current().kind != DecisionKind::Priority || !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            g.choose(Choice(0));
        }
    }
}

fn tokens(g: &Game) -> Vec<Slot> {
    (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.object(slot).flags().has(Flag::Token))
        .collect()
}

/// Each token returns the card exiled for it alone, though the enchantment that made them has
/// gone, and either of two tokens made for one card returns it.
#[test]
fn a_token_returns_the_card_exiled_for_it() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let forge = g.give(me, FORGE.name, Zone::Battlefield);
    let bears = [0; 2].map(|_| g.give(me, BEAR.name, Zone::Battlefield));
    blast(&mut g, bears[0]);
    assert_eq!(g.s.object(bears[0]).zone(), Zone::Exile);
    let first = tokens(&g);
    assert_eq!(first.len(), 2);
    blast(&mut g, bears[1]);
    let second: Vec<Slot> = (tokens(&g).into_iter())
        .filter(|slot| !first.contains(slot))
        .collect();
    assert_eq!(second.len(), 2);
    blast(&mut g, forge);

    blast(&mut g, second[1]);
    assert_eq!(g.s.object(bears[1]).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(bears[0]).zone(), Zone::Exile);
    blast(&mut g, first[0]);
    assert_eq!(g.s.object(bears[0]).zone(), Zone::Graveyard);
    // The other token of each pair finds nothing in exile.
    blast(&mut g, first[1]);
    blast(&mut g, second[0]);
    assert!(tokens(&g).is_empty());
}

/// A creature that is not a card any more, or whose card has gone from the graveyard, makes none:
/// "If you can't exile the card, ... you won't create a token."
#[test]
fn a_token_that_dies_makes_no_more() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, FORGE.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    blast(&mut g, bear);
    let made = tokens(&g);
    blast(&mut g, made[0]);
    assert_eq!(tokens(&g), [made[1]]);
}

/// The token copied "return the exiled card to its owner's hand", which names what the token
/// exiled, and gained "put the exiled card into its owner's graveyard", which names the card exiled
/// for it (see CR 607.5).
#[test]
fn a_copied_ability_does_not_find_the_card_exiled_for_the_token() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, FORGE.name, Zone::Battlefield);
    let keeper = g.give(me, KEEPER.name, Zone::Battlefield);
    blast(&mut g, keeper);
    let made = tokens(&g);
    let kept: Vec<Slot> = (g.s.in_zone(Zone::Exile).sorted(|slot| slot).into_iter())
        .filter(|&slot| slot != keeper)
        .collect();
    assert_eq!((made.len(), kept.len()), (2, 2));
    blast(&mut g, made[0]);
    assert_eq!(g.s.object(keeper).zone(), Zone::Graveyard);
    let s = &g.s;
    let in_zone = |zone| {
        kept.iter()
            .filter(move |&&slot| s.object(slot).zone() == zone)
    };
    assert_eq!(in_zone(Zone::Hand).count(), 1, "what this token exiled");
    assert_eq!(
        in_zone(Zone::Exile).count(),
        1,
        "what the other token exiled"
    );
}

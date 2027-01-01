// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 101: Birthday Party {3}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 1/1 white Human Soldier creature token and a Food token. (A Food token is an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! II, III — You may put an Aura or Equipment card from your hand or graveyard onto the
//! battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a
//! creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

const AURA_OR_EQUIPMENT: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Aura),
    Filter::Subtype(Subtype::Equipment),
]);

/// "You may put an Aura or Equipment card from your hand or graveyard onto the battlefield. If an
/// Equipment is put onto the battlefield this way, you may attach it to a creature you control."
static PUT_AND_ATTACH: Effect = sequence(&[
    may_choose_hidden(
        you(),
        Objects::And(
            &cards_in(Zone::Hand, &Players::You, AURA_OR_EQUIPMENT),
            &cards_in(Zone::Graveyard, &Players::You, AURA_OR_EQUIPMENT),
        ),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: Some(Players::You),
        tapped: false,
        linked: false,
        attacking: None,
        attacking_if: None,
        counters_if: None,
        counters: &[],
        changed: &[],
    }),
    for_each_object(
        Objects::Matching(&Objects::Those, Filter::Subtype(Subtype::Equipment)),
        &sequence(&[
            may_choose(
                you(),
                permanents(creature_you_control()),
                Prompt::new(Purpose::AttachTo).most(1),
            ),
            attach(Objects::Each, those()),
        ]),
    ),
]);

pub static CARD: CardDef = Printed::Vault101BirthdayParty
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            create_tokens(you(), &HUMAN_SOLDIER, 1),
            create_tokens(you(), &FOOD, 1),
        ])),
        Ability::chapters::<2, 3>().effect(&PUT_AND_ATTACH),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER, &FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VAULT: &str = Card::Vault101BirthdayParty;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chapter one creates a Human Soldier and a Food")
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .hand(P0, &[VAULT])
            .actions(&[
                ME.casts(VAULT),
                Resolve,
                Resolve,
                ME.controls(Token::HumanSoldierToken.name, 1),
                ME.controls(Token::FoodToken.name, 1),
            ]),
        Scenario::new("Chapter two returns an Equipment and attaches it to a creature")
            .interaction(&[Card::Bonesplitter])
            .permanents(P0, &[Permanent::new(VAULT).counters(CounterKind::Lore, 1)])
            .battlefield(P0, &[Card::GrizzlyBears, Card::HillGiant])
            .graveyard(P0, &[Card::Bonesplitter])
            .library(P0, &[Card::Plains; 3])
            .at(3, P0, TurnStep::Draw)
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.picks_up_to(Card::Bonesplitter),
                ME.picks_up_to(Card::GrizzlyBears),
                ME.controls(Card::Bonesplitter, 1),
                ME.pt(Card::GrizzlyBears, 4, 2),
            ]),
        // The ruling: an Aura with nothing it could enchant can't be chosen.
        Scenario::new("An Aura with nothing to enchant is not offered")
            .interaction(&[Card::Bonesplitter, Card::Pacifism])
            .permanents(P0, &[Permanent::new(VAULT).counters(CounterKind::Lore, 1)])
            .graveyard(P0, &[Card::Pacifism, Card::Bonesplitter])
            .library(P0, &[Card::Plains; 3])
            .at(3, P0, TurnStep::Draw)
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                // Declining and Bonesplitter.
                ME.deciding(DecisionKind::ChooseUpTo, 2),
                ME.picks_up_to(Card::Bonesplitter),
                ME.controls(Card::Bonesplitter, 1),
                ME.has(Zone::Graveyard, Card::Pacifism, 1),
            ]),
        Scenario::new("An Equipment put onto the battlefield may stay unattached")
            .interaction(&[Card::Bonesplitter])
            .permanents(P0, &[Permanent::new(VAULT).counters(CounterKind::Lore, 1)])
            .battlefield(P0, &[Card::GrizzlyBears, Card::HillGiant])
            .hand(P0, &[Card::Bonesplitter])
            .library(P0, &[Card::Plains; 3])
            .at(3, P0, TurnStep::Draw)
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.picks_up_to(Card::Bonesplitter),
                ME.done_picking(),
                ME.controls(Card::Bonesplitter, 1),
                ME.pt(Card::GrizzlyBears, 2, 2),
            ]),
    ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Caller of the Untamed {3}{G}
//! Creature — Elf Shaman, 2/4
//!
//! Before you shuffle your deck to start the game, you may reveal this card from your deck and
//! exile a creature card you drafted that isn't in your deck.
//! {X}, {T}: Create a token that's a copy of a card you exiled with cards named Caller of the
//! Untamed. X is the mana value of that card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallerOfTheUntamed
    .abilities(&[
        Ability::drafting(&Drafting::ExileBeforeShuffle {
            cards: Types::CREATURE,
            least: 1,
            or_more: false,
        }),
        Ability::activated(Cost::of(
            mana("{X}"),
            &[
                CostPart::TAP,
                CostPart::choose_exiled_x(Filter::All(&[
                    Filter::ExiledWithCardsNamed(Card::CallerOfTheUntamed),
                    mana_value_is_x(),
                ])),
            ],
        ))
        .x_from_cost()
        .effect(&create_copy(you(), Objects::Paid(CostAction::Choose))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWO_CARDS: &[DraftNotes] = &[DraftNotes {
        card: Card::CallerOfTheUntamed,
        exiled: &[Prop::GreenCreature, Prop::Flier],
        ..DraftNotes::NONE
    }];
    const FREE: &[DraftNotes] = &[DraftNotes {
        card: Card::CallerOfTheUntamed,
        exiled: &[Prop::ColorlessCreature],
        ..DraftNotes::NONE
    }];
    const HYDRA: &[DraftNotes] = &[DraftNotes {
        card: Card::CallerOfTheUntamed,
        exiled: &[Card::MistcutterHydra],
        ..DraftNotes::NONE
    }];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The card chosen as X is announced sets the cost and what the token copies")
            .noted_draft(P0, TWO_CARDS)
            .exile(P0, &[Prop::Vanilla])
            .battlefield(
                P0,
                &[
                    Card::CallerOfTheUntamed,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.activates(Card::CallerOfTheUntamed, 1),
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.chooses(DecisionKind::ChooseObject, Prop::GreenCreature),
                ME.tapped(Card::Forest, 2),
                ME.tapped(Card::CallerOfTheUntamed, 1),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
            ]),
        Scenario::new("A card whose mana value can't be paid is not offered")
            .noted_draft(P0, TWO_CARDS)
            .battlefield(P0, &[Card::CallerOfTheUntamed, Card::Forest])
            .hand(P0, &[Prop::ColorlessCreature])
            .actions(&[ME.can_activate(Card::CallerOfTheUntamed, false)]),
        Scenario::new("A card with mana value 0 costs only the tap")
            .noted_draft(P0, FREE)
            .battlefield(P0, &[Card::CallerOfTheUntamed])
            .actions(&[
                ME.activates(Card::CallerOfTheUntamed, 1),
                Resolve,
                ME.controls(Prop::ColorlessCreature, 1),
            ]),
        Scenario::new("An X in the exiled card's own mana cost is 0")
            .interaction(&[Card::MistcutterHydra])
            .noted_draft(P0, HYDRA)
            .battlefield(P0, &[Card::CallerOfTheUntamed, Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(Card::CallerOfTheUntamed, 1),
                ME.tapped(Card::Forest, 1),
                Resolve,
                ME.controls(Card::MistcutterHydra, 0),
            ]),
        Scenario::new("Each Caller its controller has finds the one set")
            .noted_draft(P1, FREE)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::CallerOfTheUntamed])
            .battlefield(P1, &[Card::CallerOfTheUntamed, Card::CallerOfTheUntamed])
            .actions(&[
                THEM.activates(Card::CallerOfTheUntamed, 1),
                Resolve,
                THEM.controls(Prop::ColorlessCreature, 1),
                THEM.activates(Card::CallerOfTheUntamed, 1),
                Resolve,
                THEM.controls(Prop::ColorlessCreature, 2),
            ]),
        Scenario::new("A player who exiled nothing can't activate it")
            .noted_draft(P1, FREE)
            .hand(P0, &[Prop::ColorlessCreature])
            .battlefield(P0, &[Card::CallerOfTheUntamed])
            .actions(&[ME.can_activate(Card::CallerOfTheUntamed, false)]),
        Scenario::new("The token copies the card chosen even once it has left exile")
            .interaction(&[Card::PullFromEternity])
            .noted_draft(P0, FREE)
            .battlefield(P0, &[Card::CallerOfTheUntamed])
            .hand(P1, &[Card::PullFromEternity])
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                ME.activates(Card::CallerOfTheUntamed, 1),
                THEM.casts(Card::PullFromEternity),
                Resolve,
                ME.has(Zone::Graveyard, Prop::ColorlessCreature, 1),
                ME.controls(Prop::ColorlessCreature, 1),
            ]),
    ];
}

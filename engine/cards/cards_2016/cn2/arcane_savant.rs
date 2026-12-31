// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcane Savant {3}{U}{U}
//! Creature — Human Wizard, 3/3
//!
//! Before you shuffle your deck to start the game, you may reveal this card from your deck and
//! exile an instant or sorcery card you drafted that isn't in your deck.
//! When this creature enters, copy a card you exiled with cards named Arcane Savant. You may cast
//! the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcaneSavant
    .abilities(&[
        Ability::drafting(&Drafting::ExileBeforeShuffle {
            cards: Types::INSTANT.union(Types::SORCERY),
            least: 1,
            or_more: false,
        }),
        when_enters(&sequence(&[
            choose(
                you(),
                Objects::All {
                    zone: Zone::Exile,
                    filter: Filter::ExiledWithCardsNamed(Card::ArcaneSavant),
                },
                Prompt::new(Purpose::Choose).most(1),
            ),
            may_cast_copy_free(you(), those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWO_CARDS: &[DraftNotes] = &[DraftNotes {
        card: Card::ArcaneSavant,
        exiled: &[Card::LightningBolt, Card::Divination],
        ..DraftNotes::NONE
    }];
    const BLAZE: &[DraftNotes] = &[DraftNotes {
        card: Card::ArcaneSavant,
        exiled: &[Card::Blaze],
        ..DraftNotes::NONE
    }];
    const SPLINTERS: &[DraftNotes] = &[DraftNotes {
        card: Card::ArcaneSavant,
        exiled: &[Card::BoneSplinters],
        ..DraftNotes::NONE
    }];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Its controller chooses which exiled card to copy, and the card stays in exile",
        )
        .interaction(&[Card::LightningBolt, Card::Divination, Card::Blaze])
        .noted_draft(P0, TWO_CARDS)
        .noted_draft(P1, BLAZE)
        .exile(P0, &[Prop::Instant])
        .hand(P0, &[Card::ArcaneSavant])
        .battlefield(P0, &[Card::Island; 5])
        .actions(&[
            ME.casts(Card::ArcaneSavant),
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, Card::LightningBolt),
            ME.chooses(DecisionKind::CastOffer, Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, Card::LightningBolt, 1),
            ME.has(Zone::Graveyard, Card::LightningBolt, 0),
        ]),
        Scenario::new("The copy may be declined")
            .interaction(&[Card::LightningBolt, Card::Divination])
            .noted_draft(P0, TWO_CARDS)
            .hand(P0, &[Card::ArcaneSavant])
            .battlefield(P0, &[Card::Island; 5])
            .actions(&[
                ME.casts(Card::ArcaneSavant),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, Card::Divination),
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                stack(0),
                ME.has(Zone::Exile, Card::Divination, 1),
            ]),
        Scenario::new("X is 0 in the copy it casts")
            .interaction(&[Card::Blaze])
            .noted_draft(P0, BLAZE)
            .hand(P0, &[Card::ArcaneSavant])
            .battlefield(P0, &[Card::Island; 5])
            .actions(&[
                ME.casts(Card::ArcaneSavant),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::Blaze),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
            ]),
        Scenario::new("The copy's additional cost is paid")
            .interaction(&[Card::BoneSplinters])
            .noted_draft(P0, SPLINTERS)
            .hand(P0, &[Card::ArcaneSavant])
            .battlefield(P0, &[Card::Island; 5])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::ArcaneSavant),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::BoneSplinters),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Graveyard, Card::ArcaneSavant, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("A stolen Arcane Savant finds nothing for a player who exiled nothing")
            .interaction(&[
                Card::RiseFromTheGrave,
                Card::LightningBolt,
                Card::Divination,
            ])
            .noted_draft(P1, TWO_CARDS)
            .hand(P0, &[Card::RiseFromTheGrave])
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P1, &[Card::ArcaneSavant])
            .actions(&[
                ME.casts(Card::RiseFromTheGrave),
                Resolve,
                Resolve,
                ME.controls(Card::ArcaneSavant, 1),
                stack(0),
                THEM.life(20),
                THEM.has(Zone::Exile, Card::LightningBolt, 1),
            ]),
        Scenario::new("The ability resolves after Arcane Savant has left")
            .interaction(&[Card::LightningBolt, Card::Divination])
            .noted_draft(P0, TWO_CARDS)
            .hand(P0, &[Card::ArcaneSavant])
            .battlefield(P0, &[Card::Island; 5])
            .hand(P1, &[Card::LightningBolt])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(Card::ArcaneSavant),
                Resolve,
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(Card::ArcaneSavant),
                Resolve,
                ME.has(Zone::Graveyard, Card::ArcaneSavant, 1),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, Card::LightningBolt),
                ME.chooses(DecisionKind::CastOffer, Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("An exiled card that has left exile can't be copied")
            .interaction(&[
                Card::LightningBolt,
                Card::Divination,
                Card::PullFromEternity,
            ])
            .noted_draft(P0, TWO_CARDS)
            .hand(P0, &[Card::ArcaneSavant])
            .battlefield(P0, &[Card::Island; 5])
            .hand(P1, &[Card::PullFromEternity])
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                ME.casts(Card::ArcaneSavant),
                Resolve,
                ME.passes(),
                THEM.casts(Card::PullFromEternity),
                THEM.targets(Card::Divination),
                Resolve,
                ME.has(Zone::Graveyard, Card::Divination, 1),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Card::LightningBolt),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];
}

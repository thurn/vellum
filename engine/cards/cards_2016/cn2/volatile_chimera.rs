// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Chimera {2}{R}
//! Creature — Elemental Chimera, 3/2
//!
//! Before you shuffle your deck to start the game, you may reveal this card from your deck and
//! exile three or more creature cards you drafted that aren't in your deck.
//! {1}{R}: Choose a card at random you exiled with cards named Volatile Chimera. This creature
//! becomes a copy of that card, except it has this ability.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "{1}{R}: Choose a card at random you exiled with cards named Volatile Chimera. This creature
/// becomes a copy of that card, except it has this ability."
const BECOMES_A_COPY: Ability =
    Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&sequence(&[
        choose_at_random(Objects::All {
            zone: Zone::Exile,
            filter: Filter::ExiledWithCardsNamed(Card::VolatileChimera),
        }),
        become_copy_except(this(), those(), ExceptIx::new(0)),
    ]));

pub static CARD: CardDef = Printed::VolatileChimera
    .abilities(&[
        Ability::drafting(&Drafting::ExileBeforeShuffle {
            cards: Types::CREATURE,
            least: 3,
            or_more: true,
        }),
        BECOMES_A_COPY,
    ])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[BECOMES_A_COPY])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &[DraftNotes] = &[DraftNotes {
        card: Card::VolatileChimera,
        exiled: &[
            Prop::GreenCreature,
            Prop::GreenCreature,
            Prop::GreenCreature,
        ],
        ..DraftNotes::NONE
    }];
    const VISIONARIES: &[DraftNotes] = &[DraftNotes {
        card: Card::VolatileChimera,
        exiled: &[
            Card::ElvishVisionary,
            Card::ElvishVisionary,
            Card::ElvishVisionary,
        ],
        ..DraftNotes::NONE
    }];

    const LANDS: &[&str] = &[
        Card::VolatileChimera,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "It becomes a copy that keeps the ability, which may choose the same card again",
        )
        .noted_draft(P0, BEARS)
        .battlefield(P0, LANDS)
        .actions(&[
            ME.activates(Card::VolatileChimera, 1),
            Resolve,
            ME.controls(Card::VolatileChimera, 0),
            ME.pt(Prop::GreenCreature, 2, 2),
            ME.has(Zone::Exile, Prop::GreenCreature, 3),
            ME.activates_granted(Prop::GreenCreature, 0),
            Resolve,
            ME.pt(Prop::GreenCreature, 2, 2),
            ME.has(Zone::Exile, Prop::GreenCreature, 3),
        ]),
        Scenario::new("An enters ability of the card copied does not trigger")
            .interaction(&[Card::ElvishVisionary])
            .noted_draft(P0, VISIONARIES)
            .battlefield(P0, LANDS)
            .actions(&[
                ME.activates(Card::VolatileChimera, 1),
                Resolve,
                ME.controls(Card::ElvishVisionary, 1),
                stack(0),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("With no card exiled for it, it stays as it is")
            .noted_draft(P1, BEARS)
            .exile(P0, &[Prop::Vanilla])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.activates(Card::VolatileChimera, 1),
                Resolve,
                ME.pt(Card::VolatileChimera, 3, 2),
            ]),
    ];
}

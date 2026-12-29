// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeritus of Ideation {3}{U}{U}
//! Creature — Human Wizard, 5/5
//!
//! Flying, ward {2}
//! This creature enters prepared.
//! Whenever this creature attacks, you may exile eight cards from your graveyard. If you do, this
//! creature becomes prepared.
//!
//! Ancestral Recall {U}
//! Instant
//!
//! Target player draws three cards.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::EmeritusOfIdeationAncestralRecall,
    PrintedShape::EmeritusOfIdeation,
    &[
        Printed::EmeritusOfIdeation
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::ward(Cost::mana(mana("{2}"))),
                Ability::replacing(&Replacement::ENTERS_PREPARED),
                Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
                    may_pay_cost(
                        you(),
                        Cost::part(&CostPart::exile(8, Zone::Graveyard, Filter::Any)),
                    ),
                    if_then(if_you_do(), &PREPARE),
                ])),
            ])
            .wordings(&[Wording::of(2).refers(&[(1, Reference::Name)])]),
        Printed::AncestralRecall.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 3))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Emeritus of Ideation exiles eight cards to be prepared")
            .battlefield(P0, &[Card::EmeritusOfIdeationAncestralRecall])
            .graveyard(P0, &[Card::Island; 8])
            .actions(&[
                ME.attacks_with("Emeritus of Ideation"),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.has_cards(Zone::Graveyard, 0),
                ME.has(Zone::Exile, "Ancestral Recall", 1),
            ]),
        Scenario::new("Emeritus of Ideation cannot exile only seven cards")
            .battlefield(P0, &[Card::EmeritusOfIdeationAncestralRecall])
            .graveyard(P0, &[Card::Island; 7])
            .actions(&[
                ME.attacks_with("Emeritus of Ideation"),
                ME.done_attacking(),
                Resolve,
                ME.has_cards(Zone::Graveyard, 7),
                ME.has(Zone::Exile, "Ancestral Recall", 0),
            ]),
    ];
}

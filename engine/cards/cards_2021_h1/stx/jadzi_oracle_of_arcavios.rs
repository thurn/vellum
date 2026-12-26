// Generated from the card store by `just card header`: notes go below the end marker.
//! Jadzi, Oracle of Arcavios {6}{U}{U}
//! Legendary Creature — Human Wizard, 5/5
//!
//! Discard a card: Return Jadzi to its owner's hand.
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, reveal the top card of your
//! library. If it's a nonland card, you may cast it by paying {1} rather than paying its mana cost.
//! If it's a land card, put it onto the battlefield.
//!
//! Journey to the Oracle {2}{G}{G}
//! Sorcery
//!
//! You may put any number of land cards from your hand onto the battlefield. Then if you control
//! eight or more lands, you may discard a card. If you do, return Journey to the Oracle to its
//! owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "By paying {1} rather than paying its mana cost."
const FOR_ONE: CastTerms = CastTerms {
    instead: Some(mana("{1}")),
    ..CastTerms::PLAIN
};

/// "You control eight or more lands."
const EIGHT_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = card_with_shape(
    Card::JadziOracleOfArcavios,
    PrintedShape::JadziOracleOfArcavios,
    &[
        Printed::JadziOracleOfArcavios.abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
                .effect(&return_to_hand(this())),
            Ability::triggered(&Trigger::casts_or_copies(
                Players::You,
                instant_or_sorcery(),
            ))
            .magecraft()
            .effect(&sequence(&[
                reveal(top_of_library(&Players::You, 1)),
                if_else(
                    Condition::Is(those(), nonland()),
                    &may_cast_on(you(), those(), &FOR_ONE),
                    &put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ),
            ])),
        ]),
        Printed::JourneyToTheOracle.abilities(&[Ability::spell().effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), land()),
                Prompt::new(Purpose::Look)
                    .any_number()
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
            if_then(
                EIGHT_LANDS,
                &sequence(&[
                    may(you(), &discard(you(), 1)),
                    if_then(if_you_do(), &return_to_hand(this())),
                ]),
            ),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JADZI: &str = Card::JadziOracleOfArcavios;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Jadzi casts the revealed creature card for {1}")
            .battlefield(P0, &[JADZI, Card::Plains, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Prop::Flier, Card::Island])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Flier),
                ME.tapped(Card::Mountain, 1),
                stack(2),
                Resolve,
                ME.controls(Prop::Flier, 1),
            ]),
        Scenario::new("Jadzi puts the revealed land card onto the battlefield")
            .battlefield(P0, &[JADZI, Card::Plains])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Card::Island, Card::Swamp])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.controls(Card::Island, 1),
                ME.library_top(&[Card::Swamp]),
            ]),
        Scenario::new("Jadzi offers no cast to a player who can't pay {1}")
            .battlefield(P0, &[JADZI, Card::Plains])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Prop::Sorcery])
            .library(P0, &[Prop::Flier, Card::Island])
            .actions(&[
                ME.casts(Prop::Sorcery),
                ME.targets(Prop::GreenCreature),
                Resolve,
                stack(1),
                ME.library_top(&[Prop::Flier]),
            ]),
    ];
}

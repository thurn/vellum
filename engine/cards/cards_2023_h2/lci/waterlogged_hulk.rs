// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterlogged Hulk {U}
//! Artifact
//!
//! {T}: Mill a card. (Put the top card of your library into your graveyard.)
//! Craft with Island {3}{U} ({3}{U}, Exile this artifact, Exile an Island you control or an Island
//! card from your graveyard: Return this card transformed under its owner's control. Craft only as
//! a sorcery.)
//!
//! Watertight Gondola
//! Artifact — Vehicle, 4/4
//!
//! Vigilance
//! Descend 8 — This Vehicle can't be blocked as long as there are eight or more permanent cards in
//! your graveyard.
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EIGHT_PERMANENT_CARDS: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::PERMANENT),
    )),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = card_with_shape(
    Card::WaterloggedHulk,
    PrintedShape::WaterloggedHulk,
    &[
        Printed::WaterloggedHulk.abilities(&[
            Ability::activated(Cost::TAP).effect(&mill(you(), 1)),
            Ability::craft(Cost::of(
                mana("{3}{U}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Subtype(Subtype::Island),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::WatertightGondola
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(Objects::This),
                    when: When::AsUsual,
                })
                .only_if(&EIGHT_PERMANENT_CARDS),
                Ability::crew(1),
            ])
            .flavor_words(&[FlavorWord::new(0, "Descend 8")]),
    ],
);

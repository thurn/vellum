// Generated from the card store by `just card header`: notes go below the end marker.
//! Uldaros Theorix {3}{U}{B}{B}
//! Legendary Creature — Elder Sphinx, 5/5
//!
//! Flying
//! When Uldaros Theorix enters, if you cast him, exile up to one target nonland card of each card
//! type from your graveyard. Copy those cards. You may cast any number of spells with total mana
//! value 6 or less from among the copies without paying their mana costs. (Permanent spells cast
//! this way become tokens.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ONE_OF_EACH_TYPE: TargetSpec = TargetSpec::up_to_one_of_each_card_type(
    TargetKind::GraveyardCard,
    Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), yours()]),
);

pub static CARD: CardDef = Printed::UldarosTheorix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(this()))
        .target(&ONE_OF_EACH_TYPE)
        .effect(&sequence(&[
            exile(target()),
            may_cast_copies_free_up_to_total(you(), those(), 6),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "An artifact creature is the artifact beside another creature, and two creatures are too many",
    )
    .hand(P0, &[Card::UldarosTheorix])
    .battlefield(
        P0,
        &[Card::Island, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
    )
    .graveyard(
        P0,
        &[Prop::ColorlessCreature, Prop::Vanilla, Prop::GreenCreature],
    )
    .actions(&[
        ME.casts(Card::UldarosTheorix),
        Resolve,
        // None, one or two of the three cards.
        ME.deciding(DecisionKind::TargetCount, 3),
        ME.target_count(2),
        ME.targets(Prop::ColorlessCreature),
        // Either creature may go beside it, and only one of them.
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
        ME.chooses(DecisionKind::CastOffer, Prop::ColorlessCreature),
        Resolve,
        Resolve,
        ME.controls(Prop::Vanilla, 1),
        ME.controls(Prop::ColorlessCreature, 1),
        ME.has(Zone::Exile, Prop::Vanilla, 1),
        ME.has(Zone::Exile, Prop::ColorlessCreature, 1),
        ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
    ]),
    // The planeswalker's mana value is 4, which leaves 2 of the total for a sorcery of 3.
    Scenario::new("A copy that would pass the total mana value is offered no more")
        .hand(P0, &[Card::UldarosTheorix])
        .battlefield(
            P0,
            &[Card::Island, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
        )
        .graveyard(P0, &[Prop::Planeswalker, Prop::UntargetedSpell])
        .actions(&[
            ME.casts(Card::UldarosTheorix),
            Resolve,
            ME.target_count(2),
            ME.targets(Prop::Planeswalker),
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 3),
            ME.chooses(DecisionKind::CastOffer, Prop::Planeswalker),
            stack(1),
            Resolve,
            ME.controls(Prop::Planeswalker, 1),
            ME.has(Zone::Exile, Prop::UntargetedSpell, 1),
        ]),
    ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! The Everflowing Well {2}{U}
//! Legendary Artifact
//!
//! When The Everflowing Well enters, mill two cards, then draw two cards.
//! Descend 8 — At the beginning of your upkeep, if there are eight or more permanent cards in your
//! graveyard, transform The Everflowing Well.
//!
//! The Myriad Pools
//! Legendary Artifact Land
//!
//! (Transforms from The Everflowing Well.)
//! {T}: Add {U}.
//! Whenever you cast a permanent spell using mana produced by The Myriad Pools, up to one other
//! target permanent you control becomes a copy of that spell until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EIGHT_PERMANENT_CARDS: Condition = Condition::Compare(
    Amount::Count(&Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::You,
        filter: Filter::Types(Types::PERMANENT),
    }),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

static COPIES_PERMANENT_SPELL: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::WheneverCast {
        spells: Filter::Types(Types::PERMANENT),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = card_with_shape(
    Card::TheEverflowingWell,
    PrintedShape::TheEverflowingWell,
    &[
        Printed::TheEverflowingWell
            .abilities(&[
                when_enters(&sequence(&[mill(you(), 2), draw(you(), 2)])),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                    .only_if(&EIGHT_PERMANENT_CARDS)
                    .effect(&transform(this())),
            ])
            .flavor_words(&[FlavorWord::new(1, "Descend 8")]),
        Printed::TheMyriadPools.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))
                .spent_only(&COPIES_PERMANENT_SPELL),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::up_to_one(TargetKind::Permanent, yours()).other())
                .effect(&become_copy(
                    target(),
                    Objects::TriggeredOn,
                    Duration::EndOfTurn,
                )),
        ]),
    ],
);

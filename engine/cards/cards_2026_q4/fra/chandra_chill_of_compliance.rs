// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Chill of Compliance {1}{U}{U}
//! Legendary Planeswalker — Chandra, loyalty 3
//!
//! +1: Surveil 1. If you put a noncreature, nonland card into your graveyard this way, put that
//! card into your hand.
//! +1: Add {U}. Spend this mana only to cast a noncreature spell.
//! −X: Tap target artifact or creature. Put X stun counters on it.
//! −6: You get an emblem with "Whenever you cast a spell, draw a card."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONCREATURE: ManaRestriction = ManaRestriction {
    cast: Filter::Not(&Filter::Types(Types::CREATURE)),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

static THOSE: Objects = Objects::Those;

static EMBLEM: CardDef = card(
    "Chandra, Chill of Compliance Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&draw(you(), 1)),
    ])],
);

pub static CARD: CardDef = Printed::ChandraChillOfCompliance
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            surveil(you(), 1),
            return_to_hand(Objects::Matching(
                &THOSE,
                Filter::Not(&Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ])),
            )),
        ])),
        Ability::activated(Cost::loyalty(1)).effect(&add_restricted_mana_of_kind(
            you(),
            ManaColor::Blue,
            Amount::Fixed(1),
            &NONCREATURE,
        )),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::Stun,
                    count: Amount::X,
                },
            ])),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

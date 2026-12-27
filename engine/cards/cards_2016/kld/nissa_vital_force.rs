// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Vital Force {3}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 5
//!
//! +1: Untap target land you control. Until your next turn, it becomes a 5/5 Elemental creature
//! with haste. It's still a land.
//! −3: Return target permanent card from your graveyard to your hand.
//! −6: You get an emblem with "Whenever a land you control enters, you may draw a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LAND: Filter = Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]);

const LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(YOUR_LAND),
);

pub static EMBLEM: CardDef = card(
    "Nissa, Vital Force Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::triggered(&LAND_ENTERS).effect(&may(you(), &draw(you(), 1)))])],
);

pub static CARD: CardDef = Printed::NissaVitalForce
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::one(TargetKind::Permanent, YOUR_LAND))
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::UntilYourNextTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::UntilYourNextTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);

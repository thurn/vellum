// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora, Master of the Depths {2}{G}{U}
//! Legendary Planeswalker — Kiora, loyalty 4
//!
//! +1: Untap up to one target creature and up to one target land.
//! −2: Reveal the top four cards of your library. You may put a creature card and/or a land card
//! from among them into your hand. Put the rest into your graveyard.
//! −8: You get an emblem with "Whenever a creature you control enters, you may have it fight target
//! creature." Then create three 8/8 blue Octopus creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Kiora, Master of the Depths
static OCTOPUS: CardDef = Token::OctopusToken.card();

pub static EMBLEM: CardDef = card(
    "Kiora, Master of the Depths Emblem",
    &[Face::EMPTY
        .abilities(&[Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(creature_you_control()),
                )
            },
        )
        .target(&TargetSpec::creature())
        .effect(&may(you(), &fight(Objects::TriggeredOn, target())))])
        .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])],
);

/// Up to one card that `filter` accepts, put into its owner's hand.
const fn up_to_one(filter: Filter) -> Choose {
    Choose {
        count: 1,
        up_to: true,
        filter,
        to: PutTo::Hand { reveal: false },
        different: None,
    }
}

pub static CARD: CardDef = Printed::KioraMasterOfTheDepths
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, creature()),
                TargetSpec::up_to_one(TargetKind::Permanent, land()),
            ])
            .effect(&Effect::Untap(Objects::And(&target(), &nth_target(1)))),
        Ability::activated(Cost::loyalty(-2)).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseThenRevealed(
                &const { up_to_one(creature()) },
                &const { up_to_one(land()) },
            ),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::activated(Cost::loyalty(-8)).effect(&sequence(&[
            get_emblem(you(), &EMBLEM),
            create_tokens(you(), &OCTOPUS, 3),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::StopThen])])
    .card()
    .creating(&[&EMBLEM, &OCTOPUS]);

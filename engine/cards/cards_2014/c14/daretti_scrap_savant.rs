// Generated from the card store by `just card header`: notes go below the end marker.
//! Daretti, Scrap Savant {3}{R}
//! Legendary Planeswalker — Daretti, loyalty 3
//!
//! +2: Discard up to two cards, then draw that many cards.
//! −2: Sacrifice an artifact. If you do, return target artifact card from your graveyard to the
//! battlefield.
//! −10: You get an emblem with "Whenever an artifact is put into your graveyard from the
//! battlefield, return that card to the battlefield at the beginning of the next end step."
//! Daretti, Scrap Savant can be your commander.
// End of the generated card header.

use crate::prelude::*;

const ARTIFACT_OF_YOURS_DIES: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::BATTLEFIELD,
    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
)
.whose(Players::You);

pub static EMBLEM: CardDef = card(
    "Daretti, Scrap Savant Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&ARTIFACT_OF_YOURS_DIES).effect(&delay_with(1, that_card())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])],
);

pub static CARD: CardDef = Printed::DarettiScrapSavant
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[
            discard_up_to(you(), 2),
            Effect::Draw {
                player: you(),
                count: Amount::ThatMany,
            },
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
                if_then(Condition::Did, &return_to_battlefield(target())),
            ])),
        Ability::activated(Cost::loyalty(-10)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}

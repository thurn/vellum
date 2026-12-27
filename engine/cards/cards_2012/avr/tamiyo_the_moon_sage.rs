// Generated from the card store by `just card header`: notes go below the end marker.
//! Tamiyo, the Moon Sage {3}{U}{U}
//! Legendary Planeswalker — Tamiyo, loyalty 4
//!
//! +1: Tap target permanent. It doesn't untap during its controller's next untap step.
//! −2: Draw a card for each tapped creature target player controls.
//! −8: You get an emblem with "You have no maximum hand size" and "Whenever a card is put into your
//! graveyard from anywhere, you may return it to your hand."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const PUT_IN_YOUR_GRAVEYARD: Trigger =
    Trigger::put_into_graveyard_from(ZoneSet::ALL, Subject::A(Filter::Not(&Filter::Token)))
        .whose(Players::You);

pub static EMBLEM: CardDef = card(
    "Tamiyo, the Moon Sage Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        Ability::triggered(&PUT_IN_YOUR_GRAVEYARD).effect(&may(
            you(),
            &return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard)),
        )),
    ])],
);

pub static CARD: CardDef = Printed::TamiyoTheMoonSage
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::player())
            .effect(&Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[creature(), Filter::Tapped]),
                )),
            }),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);

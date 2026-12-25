// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Sylex {3}
//! Legendary Artifact
//!
//! {2}{W}{W}, {T}, Exile Urza's Sylex: Each player chooses six lands they control. Destroy all
//! other permanents. Activate only as a sorcery.
//! When Urza's Sylex is put into exile from the battlefield, you may pay {2}. If you do, search
//! your library for a planeswalker card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_LANDS: Objects =
    permanents_controlled_by(&Players::ThatPlayer, Filter::Types(Types::LAND));

/// "Each player chooses six lands they control": what they choose is kept together, and every
/// other permanent is destroyed.
const EACH_CHOOSES: Effect = for_each_player(
    Players::EachPlayer,
    &Effect::ChooseCards {
        player: Players::ThatPlayer,
        among: THEIR_LANDS,
        count: Amount::Fixed(6),
        limit: PickLimit::Exactly,
        prompt: Prompt::new(Purpose::Choose).places(Place::None, Place::None),
    },
);

static EVERY_PERMANENT: Objects = permanents(Filter::Any);

pub static CARD: CardDef = Printed::UrzasSylex
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{W}{W}"),
            &[CostPart::TAP, CostPart::EXILE],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            EACH_CHOOSES,
            destroy(Objects::ExceptThose(&EVERY_PERMANENT)),
        ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PermanentOrCardPutIntoExile {
                        from: ZoneSet::BATTLEFIELD,
                    },
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(
                if_you_do(),
                &search(
                    you(),
                    Filter::Types(Types::PLANESWALKER),
                    Found::RevealToHand,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SYLEX: &str = Card::UrzasSylex;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Urza's Sylex: each player keeps six lands and nothing else")
        .interaction(&[Card::LlanowarElves])
        .battlefield(
            P0,
            &[
                SYLEX,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .battlefield(
            P1,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                Card::LlanowarElves,
            ],
        )
        .actions(&[
            ME.activates(SYLEX, 0),
            // The exile trigger resolves first.
            Resolve,
            ME.no(),
            Resolve,
            // The other five are alike, so no one is asked about them.
            THEM.picks(Card::Forest),
            ME.controls(Card::Plains, 6),
            THEM.controls(Card::Mountain, 5),
            THEM.controls(Card::Forest, 1),
            THEM.controls(Card::LlanowarElves, 0),
        ])];
}

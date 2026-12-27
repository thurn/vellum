// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Emancipation {4}{G}{W}{U}
//! Creature — Avatar, 5/7
//!
//! When this creature enters, destroy up to three other target nonland permanents. For each of
//! those permanents, its controller creates a 3/3 white Angel creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SoulOfEmancipation
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(3, TargetKind::Permanent, nonland()).other())
        .effect(&sequence(&[
            destroy(target()),
            for_each_object(
                target(),
                &create_tokens(controller_of(Objects::Each), &ANGEL, 1),
            ),
        ]))])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOUL: &str = Card::SoulOfEmancipation;
    const ANGEL: &str = Token::AngelToken.name;
    const BASE: Scenario = Scenario::setup().hand(P0, &[SOUL]).battlefield(
        P0,
        &[
            Card::Forest,
            Card::Plains,
            Card::Island,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Prop::Vanilla,
        ],
    );

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Soul of Emancipation gives an Angel to each destroyed permanent's controller")
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .actions(&[
                ME.casts(SOUL),
                Resolve,
                ME.target_count(2),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                Resolve,
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.controls(ANGEL, 1),
                THEM.controls(ANGEL, 1),
            ]),
        BASE.titled("Soul of Emancipation gives Angels for legal targets, even a shielded one")
            .interaction(&[Card::Unsummon])
            .hand(P0, &[SOUL, Prop::Thief])
            .hand(P1, &[Card::Unsummon])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Forest),
                ],
            )
            .battlefield(P1, &[Card::Island, Prop::Flier, Prop::Equipment])
            .permanents(
                P1,
                &[Permanent::new(Prop::Shielded).counters(CounterKind::Shield, 1)],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Prop::Thief,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.x(1),
                Resolve,
                Resolve,
                ME.controls(Prop::Equipment, 1),
                ME.casts(SOUL),
                Resolve,
                ME.target_count(3),
                ME.targets(Prop::Equipment),
                ME.targets(Prop::Shielded),
                ME.targets(Prop::Flier),
                THEM.casts(Card::Unsummon),
                THEM.targets(Prop::Flier),
                Resolve,
                THEM.has(Zone::Hand, Prop::Flier, 1),
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
                THEM.controls(Prop::Shielded, 1),
                THEM.counters(Prop::Shielded, CounterKind::Shield, 0),
                ME.controls(ANGEL, 1),
                THEM.controls(ANGEL, 1),
            ]),
    ];
}

// Generated from the card store by `just card header`: notes go below the end marker.
//! Mega Flare {2}{R}
//! Sorcery
//!
//! Kicker {3}{R}{R}
//! If this spell was kicked, create a 6/6 red Dragon creature token with flying.
//! For each opponent, choose up to one target creature that player controls. Mega Flare deals
//! damage equal to the greatest power among creatures you control to each of the chosen creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

const OPPONENTS_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]);

const GREATEST_POWER: Amount = Amount::Greatest(
    Stat::Power,
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MegaFlare
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{R}{R}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(u8::MAX, TargetKind::Permanent, OPPONENTS_CREATURE)
                .different(Quality::Controller),
        )
        .effect(&sequence(&[
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &create_tokens(you(), &DRAGON, 1),
            ),
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: GREATEST_POWER,
            },
        ]))])
    .card()
    .creating(&[&DRAGON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::MegaFlare;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Kicked Mega Flare creates Dragon before computing greatest power")
            .battlefield(P0, &[Card::Mountain; 8])
            .hand(P0, &[SPELL])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                KICKED,
                ME.target_count(1),
                Resolve,
                ME.controls(Token::DragonToken.name, 1),
                Player(P1).controls(Prop::GreenWhiteCreature, 0),
            ]),
        Scenario::new(
            "Unkicked Mega Flare deals greatest power among your creatures in three seats",
        )
        .seats(3)
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Prop::GreenCreature,
            ],
        )
        .hand(P0, &[SPELL])
        .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla])
        .battlefield(P2, &[Prop::GreenWhiteCreature])
        .actions(&[
            ME.casts(SPELL),
            ME.target_count(2),
            ME.targets(Prop::GreenCreature),
            Resolve,
            Player(P1).controls(Prop::GreenCreature, 0),
            Player(P1).controls(Prop::Vanilla, 1),
            Player(P2).controls(Prop::GreenWhiteCreature, 1),
        ]),
        Scenario::new("Kicked Mega Flare with no opponent creatures still creates the Dragon")
            .battlefield(P0, &[Card::Mountain; 8])
            .hand(P0, &[SPELL])
            .actions(&[KICKED, Resolve, ME.controls(Token::DragonToken.name, 1)]),
    ];
}

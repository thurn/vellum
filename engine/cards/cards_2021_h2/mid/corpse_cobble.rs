// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Cobble {U}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice any number of creatures.
//! Create an X/X blue and black Zombie creature token with menace, where X is the total power of
//! the sacrificed creatures.
//! Flashback {3}{U}{B} (You may cast this card from your graveyard for its flashback cost and any
//! additional costs. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An X/X blue and black Zombie creature token with menace".
static ZOMBIE: CardDef = Token::ZombieTokenUb
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::sized_by_x()])
    .card();

static STITCHED: SizedTokens = SizedTokens {
    player: Players::You,
    token: &ZOMBIE,
    count: Amount::Fixed(1),
    size: Amount::Paid(PaidAmount::TotalPowerPaid),
};

pub static CARD: CardDef = Printed::CorpseCobble
    .additional_cost(&[CostPart::sacrifice_any_number(creature())])
    .abilities(&[Ability::spell().effect(&Effect::CreateSizedTokens(&STITCHED))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}{B}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COBBLE: &str = Card::CorpseCobble;
    const ZOMBIE: &str = super::ZOMBIE.name;

    pub const SCENARIOS: &[Scenario] = &[
        // A 2/1 with two +1/+1 counters and a 2/2 have 6 power together.
        Scenario::new("the Zombie is as large as the sacrificed creatures' powers together")
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Swamp),
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2),
                    Permanent::new(Prop::GreenCreature),
                ],
            )
            .hand(P0, &[COBBLE])
            .actions(&[
                ME.casts(COBBLE),
                ME.picks_up_to(Prop::Vanilla),
                ME.picks_up_to(Prop::GreenCreature),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                Resolve,
                ME.controls(ZOMBIE, 1),
                ME.token_pt(ZOMBIE, 6, 6),
            ]),
        // "You may choose to sacrifice no creatures to pay the additional cost."
        Scenario::new("with no creature sacrificed the Zombie is 0/0 and dies")
            .battlefield(P0, &[Card::Island, Card::Swamp, Prop::Vanilla])
            .hand(P0, &[COBBLE])
            .actions(&[
                ME.casts(COBBLE),
                ME.done_picking(),
                Resolve,
                ME.controls(ZOMBIE, 0),
                ME.controls(Prop::Vanilla, 1),
            ]),
        // "If you cast Corpse Cobble using flashback, you still pay its additional cost".
        Scenario::new("cast with flashback it still takes the creatures and is then exiled")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Prop::Vanilla,
                ],
            )
            .graveyard(P0, &[COBBLE])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: COBBLE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.picks_up_to(Prop::Vanilla),
                Resolve,
                ME.token_pt(ZOMBIE, 2, 2),
                ME.has(Zone::Exile, COBBLE, 1),
            ]),
    ];
}

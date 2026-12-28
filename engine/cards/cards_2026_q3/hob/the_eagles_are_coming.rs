// Generated from the card store by `just card header`: notes go below the end marker.
//! The Eagles Are Coming! {1}{W}
//! Instant
//!
//! Kicker {2}{W}{W} (You may pay an additional {2}{W}{W} as you cast this spell.)
//! Choose target creature you own. If this spell was kicked, instead choose any number of target
//! creatures you own. Return each chosen creature to your hand. At the beginning of the next
//! upkeep, create a 4/4 white Bird Soldier creature token with flying for each creature returned to
//! your hand this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD_SOLDIER: CardDef = Token::BirdSoldierToken.keywords(Keywords::FLYING).card();

const OWNED: Filter = Filter::All(&[creature(), Filter::Owned(&Players::You)]);

/// The creatures returned that reached a hand, tokens included. A commander put into the command
/// zone instead was not returned.
static IN_HAND: Objects = Objects::Matching(&Objects::Those, Filter::InZone(Zone::Hand));

pub static CARD: CardDef = Printed::TheEaglesAreComing
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::permanent(OWNED).unless_paid(CastingKind::Kicker),
                TargetSpec::permanent(OWNED)
                    .range(0, u8::MAX)
                    .if_paid(CastingKind::Kicker),
            ])
            .effect(&sequence(&[
                if_else(
                    Condition::Paid(CastingKind::Kicker),
                    &return_to_hand(nth_target(1)),
                    &return_to_hand(target()),
                ),
                delay_carrying(1, Amount::Count(&IN_HAND)),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer).next()).effect(
            &create_tokens_arriving(you(), &BIRD_SOLDIER, carried(), Arrival::NONE),
        ),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&BIRD_SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("cast in an opponent's turn, it makes the token in your own next upkeep")
                .at(2, P1, TurnStep::PostcombatMain)
                .battlefield(P0, &[Prop::Vanilla, Card::Plains, Card::Plains])
                .hand(P0, &[Card::TheEaglesAreComing])
                .actions(&[
                    ME.casts(Card::TheEaglesAreComing),
                    ME.has(Zone::Hand, Prop::Vanilla, 1),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.controls("Bird Soldier Token", 1),
                ]),
        ];
}

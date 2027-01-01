// Generated from the card store by `just card header`: notes go below the end marker.
//! Finishing Move {2}{G}
//! Sorcery
//!
//! You get {TK}{TK}, then you may put a sticker on a nonland permanent you own. Target creature you
//! control deals damage equal to its power to target creature you don't control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinishingMove
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(creature_you_control()),
            TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
        ])
        .effect(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 2),
            may_put_sticker(nonland_permanent_you_own()),
            Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHEETS: &[SheetId] = &[SheetId::new(1)];
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a power sticker put on the attacker changes its damage")
            .hand(P0, &[Card::FinishingMove])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 1,
                }],
            )
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(Card::FinishingMove),
                Resolve,
                ME.puts_sticker(0, 9),
                ME.pt(Prop::GreenCreature, 5, 3),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("with no sheets the creature deals its unchanged power")
            .hand(P0, &[Card::FinishingMove])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Card::FinishingMove),
                Resolve,
                ME.player_counters(CounterKind::Ticket, 2),
                THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 0),
            ]),
    ];
}

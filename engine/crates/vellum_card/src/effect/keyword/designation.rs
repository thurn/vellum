//! [`DesignationEffect`]: the instructions that give permanents a designation or end one, reached
//! through [`KeywordEffect::Designation`].

#[cfg(doc)]
use crate::effect::KeywordEffect;
use crate::effect::Objects;

/// An instruction that makes permanents renowned, saddled, suspected, goaded or detained, or ends
/// that (CR 701.35, CR 701.60, CR 702.112, CR 702.171).
#[derive(Clone, Copy, Debug)]
pub enum DesignationEffect {
    /// "Detain [permanents]" ([CR 701.35a]): "Certain spells and abilities can detain a
    /// permanent. Until the next turn of the controller of that spell or ability, that permanent
    /// can’t attack or block and its activated abilities can’t be activated." One that attacks or
    /// blocks already goes on doing so. It starts [`crate::DETAINED`] on each. The outcome is the
    /// permanents detained. Tax Collector.
    ///
    /// [CR 701.35a]: https://yawgatog.com/resources/magic-rules/#R70135a
    Detain(Objects),
    /// "[Permanents] become renowned" ([CR 702.112b]): "Renowned is a designation that has no
    /// rules meaning other than to act as a marker that the renown ability and other spells and
    /// abilities can identify. Only permanents can be or become renowned." An object that is
    /// not on the battlefield is not affected, and a renowned permanent stays so until it
    /// leaves. Renown's instruction ([`crate::Ability::renown`]): Topan Freeblade, Consul's
    /// Lieutenant, Rhox Maulers.
    ///
    /// [CR 702.112b]: https://yawgatog.com/resources/magic-rules/#R702112b
    BecomeRenowned(Objects),
    /// "[Permanents] become saddled until end of turn" ([CR 702.171b]): "Saddled is a
    /// designation that has no rules meaning other than to act as a marker that spells and
    /// abilities can identify. Only permanents can be or become saddled. Once a permanent has
    /// become saddled, it stays saddled until the end of the turn or it leaves the battlefield.
    /// Being saddled is not a part of the permanent's copiable values." Saddle's effect
    /// ([`crate::Ability::saddle`]): Caustic Bronco, Guardian Sunmare, District Mascot.
    ///
    /// [CR 702.171b]: https://yawgatog.com/resources/magic-rules/#R702171b
    BecomeSaddled(Objects),
    /// "Suspect [creatures]" ([CR 701.60a]): "That creature becomes suspected until it leaves the
    /// battlefield or until a spell or ability causes it to no longer be suspected." A suspected
    /// creature has [`crate::SUSPECTED_KEYWORDS`], and one that is suspected already is not affected
    /// ([CR 701.60d]). J. Jonah Jameson.
    ///
    /// [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
    /// [CR 701.60d]: https://yawgatog.com/resources/magic-rules/#R70160d
    Suspect(Objects),
    /// "[Creatures] are no longer suspected" ([CR 701.60a]): "That creature becomes suspected until
    /// it leaves the battlefield or until a spell or ability causes it to no longer be suspected."
    /// It loses what being suspected gave it, and keeps menace or "can’t block" from anything else.
    /// One that isn't suspected is not affected. "If you do" after it asks whether any creature
    /// stopped being suspected. Absolving Lammasu, Eliminate the Impossible.
    ///
    /// [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
    Unsuspect(Objects),
    /// "[Creatures] are no longer goaded": it ends each goad that [`Effect::Goad`] started on
    /// them, whichever players goaded them ([CR 701.15a]): "Until the next turn of the controller
    /// of that spell or ability, that creature is goaded." An effect that says itself for how long
    /// a creature is goaded, and a static ability that says it is, go on, so a creature they are
    /// about is still goaded. One that isn't goaded is not affected. Serene Sleuth.
    ///
    /// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
    Ungoad(Objects),
    /// "Goad all creatures with a name chosen for this" ([CR 701.15a]): each creature on the
    /// battlefield, whoever controls it, that has any of the card names chosen for the source, those
    /// that [`Effect::LinkChosen`] kept for it and the one this resolution chose. A source that has
    /// left is read as it was. Day of the Moon.
    ///
    /// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
    GoadNamedHere,
}

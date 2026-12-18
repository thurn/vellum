story table 1440x900 desktop
// A priority that offers a combo shortcut named for a card with a long name, while every card of
// a full hand is playable. The combo button keeps the dock's standard width, so the dock does not
// grow left over the hand's rightmost cards. Arena has no combo shortcut ("Combo shortcut" under
// "Not seen in Arena" in UI Conventions).
card "Swamp" #0 battlefield.yours.lands
card "Island" #1 battlefield.yours.lands
card "Forest" #2 battlefield.yours.lands
card "Acererak the Archlich" #4 battlefield.yours.creatures
card "Lightning Bolt" #10 hand.yours
card "Counterspell" #11 hand.yours
card "Brainstorm" #12 hand.yours
card "Ponder" #13 hand.yours
card "Force of Will" #14 hand.yours
card "Dark Ritual" #15 hand.yours
card "Swords to Plowshares" #16 hand.yours
card "Daze" #17 hand.yours
card "Plains" #20 battlefield.theirs.lands
prompt {"id":{"session":1,"seq":7},"kind":"priority","candidates":[{"label":"Pass","option":{"kind":"pass"},"payments":[],"blocks":[],"nth":null,"targets":[]}],"resolving":null,"prompt":{"revision":0,"purpose":"priority","part":"pick","title":"","words":{"confirm":"","counted":"","decline":"Pass","yes":"","no":"","auto":"","cancel":"Cancel","piles":["",""]},"count":null,"about":[],"from":null,"marks":[{"mark":"eligible","on":{"kind":"object","slot":10}},{"mark":"eligible","on":{"kind":"object","slot":11}},{"mark":"eligible","on":{"kind":"object","slot":12}},{"mark":"eligible","on":{"kind":"object","slot":13}},{"mark":"eligible","on":{"kind":"object","slot":14}},{"mark":"eligible","on":{"kind":"object","slot":15}},{"mark":"eligible","on":{"kind":"object","slot":16}},{"mark":"eligible","on":{"kind":"object","slot":17}}],"previews":[],"buttons":[{"id":{"kind":"decline"},"label":"Pass","caption":"","enabled":true,"primary":true},{"id":{"kind":"passOn"},"label":"To End","caption":"","enabled":true,"primary":false}],"body":{"shape":"pick","tray":[],"least":0,"most":1,"picked":[],"warned":[]}},"passTo":{"kind":"step","step":"end"},"passOn":{"kind":"step","step":"end"},"source":null,"halt":false,"cancellable":false,"undo":0,"undoDepth":0,"refused":[],"shortcuts":[{"offer":0,"card":"Acererak the Archlich","outcome":{"kind":"win"}}]}
action still

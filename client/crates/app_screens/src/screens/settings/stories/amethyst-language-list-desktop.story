story table 1440x900 desktop
// The Language list opened on the settings card, scrolled so that its rows lie over the
// headings below it. The list is opaque and covers those headings. The scroll of 1250 points
// keeps Card Language inside the menu body at every font scale the matrix runs: at 100% it
// stands near the body's top, and at 150%, whose rows are taller, near its bottom.
message {"kind":"event","event":"vellum-client-open","payload":"start"}
action still
action press button "Settings"
action still
action wheel region "menu body" 0,-1250
action still
action still
action press button "Card Language"
action still

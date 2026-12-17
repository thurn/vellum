story table 1728x1117 desktop
// The Report bug window over Settings with a dropdown list open, first reported with the
// Resolution list: the list stays beneath the window. Keyboard focus first scrolls the Graphics
// rows into view, so Quality Level can be pressed in every test window.
message {"kind":"event","event":"vellum-client-open","payload":"start"}
action still
action press button "Settings"
action still
action key Tab
action key ArrowDown
action key ArrowDown
action key ArrowDown
action key ArrowDown
action still
action press button "Quality Level"
action still
action key Cmd+B
action still
action key Space
action still

UMK3 - dev build
================

This is the program only. It needs your own MAME ROM set of Ultimate Mortal
Kombat 3, umk3.zip (of a split set, mk3.zip too). Put it beside the program, or
choose it when asked the first time.

Linux    ./umk3          (needs a Vulkan or OpenGL driver, and ALSA)
Windows  umk3.exe        (not signed: "More info", "Run anyway")
macOS    UMK3.app        (not signed: the first time, in a terminal,
                          xattr -dr com.apple.quarantine UMK3.app
                          or System Settings, Privacy & Security, Open Anyway)

Online: start, then ONLINE in the menu. The same lobby as
https://texturepacks.art/umk3/ - browser players and these builds meet there.
It updates itself: when it starts it looks for a newer build on GitHub,
downloads it and restarts into it (umk3.old is the one it replaced, removed the
next time). UMK3_NO_UPDATE=1 turns that off.

Player 1's keys: arrows, Q high punch, A low punch, E high kick, D low kick,
W block, S run, 1 start, 5 coin. Menu, Options, Controls changes them.
Gamepads work. F7 picture filter, F8 vector mode, F11 full screen, Tab fast,
Escape quits (in an online match: twice, leaves it).

Source, problems: https://github.com/DabDavis/umk3-rust

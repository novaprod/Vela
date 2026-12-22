# Changelog

## 1.9.2

- A diagnostic aid no longer looks at which keyboard keys are held. It never wrote or sent anything unless a file was made by hand to turn it on, but it did not belong in a published version.
- Vela can also be packaged for the Microsoft Store, which signs it and keeps it up to date. The GitHub version stays as it is.

## 1.9.1

- An update waits for the game you are playing to end before it installs.
- The installer no longer carries folder names from the computer it was built on.

## 1.9.0 · Ultra Alpha

- Signed updates from the latest published GitHub release are checked at startup.
- Added Windows Gaming Input for Windows-mapped controllers alongside XInput and Sony HID.

## 1.8.1

- Clean-up: parts of the program nobody used are gone.

## 1.8.0

- On-screen keyboard: View slides it off the screen for a moment, to see what is below, and any button brings it back. Pressing the right stick moves it to the top or the bottom.
- Vibration is High, Medium, Low or Off.
- "Try your controller": the triggers are drawn again and sink as you pull them.
- When a desktop's own launcher comes up by itself while you are using the controller, Vela takes its place back.
- The Breath and Retro sounds are gone; who had them now hears the sounds of the theme.

## 1.7.0

- The on-screen keyboard is a whole keyboard: Ctrl, Alt, Shift and Windows wait for the next key, there are pages for signs and for F1 to F12, one press copies, cuts, pastes, undoes or selects everything, and holding X keeps erasing. It leaves the sides of the screen free and moves to the top when it covers what you write.
- Apps: a search field in sight at the top, also on Y. X opens the options of an app, as on Home.
- "Try your controller" is new: a large drawing that moves with yours, triggers that fill and vibrate, a mark on every button already tried, and the reach and the resting point of each stick. Hold B to leave.
- Vibration has a strength instead of only on and off.
- New sounds: creamy keyboard, bubble wrap and dial. Strings and bells are gone.
- A controller that loses its signal for a few seconds no longer hides Vela, and the parked pointer stays away from the corners and the bottom of the screen, where other programs react to it.

## 1.6.0

- Index has a new design: large names, and a strip of covers that runs beside them. Left and right hop between games and apps.
- Seven new menu sounds: marimba, soft piano, strings, drops, keyboard, breath and bells. "Change menu sounds" opens a list you move through to hear them, like themes and layouts.
- Achievement pictures now load for every game, and news shows the cover the studio gave it, in your language when there is one.
- Front row: the frame around the chosen game is no longer cut at the top.
- On a game's page the trailer takes the place of the picture instead of lying over it, and the page comes up as one sheet.
- The Index preview in "Change Home layout" follows the game you are looking at.

## 1.5.0

- The game page works like a store page: what players think with a few reviews, how many are playing now, the latest news, your achievements on Steam games, and a few silent seconds of the game in motion at the top. The same for every store, as long as Steam sells the game too; no account and no key
- Details come up from the bottom of the screen and go back down
- Library: store, order and hidden games are buttons in sight beside the tabs, instead of a panel behind X, and X opens the details like everywhere else
- Choosing a theme or a layout shows the whole Home beside the list, with nothing cut
- Settings: left always goes back to the menu; volume and brightness move only after A takes hold of them

## 1.4.0

- The game page tells the few things people look for in big figures, how it is played with icons, and the minimum requirements as short facts instead of a block of text
- In Windows apps the D-pad goes to the control that really lies that way: it skips invisible boxes, measures from edge to edge and no longer turns into Tab when a window is slow
- In Windows apps A clicks and X right-clicks again when the stick moves the mouse; after the D-pad they act on the control it reached
- Settings open on Personalise: your own Home in small with the theme, the layout and the menu sounds beside it, each one press away
- Choosing a theme or a layout, left and right go through the games so the movement can be tried, and the logo no longer covers the title
- Details on the cover shows its button in its own colour, so its X no longer looks like a close button
- Apps are centred under Grand Carousel, Front Row and Grid; Play on Shelf is smaller; the Focus layout is gone; Activity is the last tab
- In desktop apps the D-pad can leave text boxes and the ends of lists, and A opens the on-screen keyboard in a text box.
- Apps among the games keep their own icon on its colour and never get covers from the web; wrong pictures already saved are removed, and cover search is stricter so it picks only the right game.
- Epic titles lose stray question marks left by lost signs, and Steam tools and videos stay out of the not-installed list.
- The Library explains itself: three tabs only, On this PC, To install and Favorites, each with its count, while store, order and hidden games live in one Filter and sort panel on X with a pill naming the store in use; covers to install keep their full colour with a download mark and A installs from there, search looks through every game, and each empty view says what to do

## 1.3.0

- Games you own but have not installed are in the Library too, dimmed with a download mark and after the others in every order: their page has Install, which opens the store on the game, and they stay off Home until they are on this PC
- Uninstall, in a game's options: its store or its own uninstaller does the work, after one clear last look at what will be deleted; Epic and GOG open their library, and when nothing safe can be run Vela says so
- Games on Home can be put in your own order: "Move on Home" in a game's options, then the arrows carry it and A keeps the place. Among recent games it stays where you put it while the others follow what you played last; among favorites the order is all yours.
- The left stick moves the mouse more precisely: a round dead zone with a smooth start, a gentle curve that moves a pixel at a time near the centre and goes fast at full tilt, and a soft speed-up after holding the stick at its edge for a quarter of a second
- Pointer speed follows the screen resolution and DPI, so it feels the same at 1080p and 4K, and holding LT slows it to about a third for fine aiming
- Clicks are steadier: while A is pressed or for 80 ms after the stick comes back near the centre, tiny stick movements are ignored, while dragging with A held still works
- Stick movement is framerate independent and carries leftover fractions over, and the right stick scrolls with a curve and the same smooth leftover steps

## 1.2.0

- Themes made again from scratch, each with one idea and no decoration: Vela, Cover art (the game's picture fills the screen), Midnight, Black for OLED screens, Deep Sea and Dusk. Amber, Arcade, Forest and Graphite are gone: who used them gets Vela, or Black instead of Graphite
- Theme and layout are chosen in front of the real Home with your own games: move through the names on the left and the Home changes at once, A keeps it, B leaves everything as it was
- "Use the controller as a mouse" is now remembered for each app and each game, and stays as you left it when you come back
- Netflix, Spotify and Twitch open as TV: the page grows to couch size, loads on a dark screen with no white flash, keeps only what a controller needs, and its rows of tiles walk like TV rows under a bigger highlight
- A opens the tile and B goes back one step at a time: the title page, then the player, then the page before, while everything the rows cannot reach stays a plain arrow walk away
- Netflix's player keeps its own keys (A pauses, the arrows seek ten seconds, B leaves) and Twitch hides the chat, so the player fills the screen
- Controller vibration now follows the launcher: a tiny tick as the selection moves, at most one every 70 ms and lighter when moving fast
- A soft bump when a list cannot move any further
- A firmer short pulse when selecting or launching
- Two soft pulses when something goes wrong
- One pulse when the Home menu opens
- No new thread for each vibration, and the motors stay still when no controller is connected
- Menu sounds are warmer: soft attack, natural decay, detuned partials and a touch of filtered noise, quieter moves than selects, and a tiny pitch change each time
- A soft tick plays when Recent and Favorites change
- The Home menu has its own sound when it opens and a different one when it closes
- Launching a game climbs a warm chord, and closing a game back to Vela plays a soft welcome
- Errors and the end of a list play low, soft sounds instead of sharp beeps
- On-screen keyboard keys give a very short click
- Switches sound different when they turn on and when they turn off
- The on-screen keyboard moves straight up and down to the key above or below, remembers the column through the space row, and steps out to the text field or the page at its edges
- An app that stands among your games opens the way it does from the Apps screen, so it never shows a launch screen and holding Home always comes straight back
- Opening an app that stands among your games moves it to the front of Home again
- Grid shows four or five covers per row with the selected title in large type below
- Focus puts one game and a large Play button up front, with the next games beside it
- Index highlights the current title and lets you jump between initials with left and right or a click
- Grand Carousel grows the middle cover huge and fills the whole room behind it with the selected game's art
- Shelf fills the screen with the game's hero picture, title, play time and Play, and keeps one row of covers by the bottom edge with the chosen one taller
- Front Row lines every game up side by side, all big and in view at once: the layout for a small library

- Arcade keeps the focus frame inside the selected item and drops the orange shadow
- Paper is retired and its users start with Vela
- Graphite pairs warm grey with sage green and Night pairs deep navy with amber
- The quick guide previews Classic, Showcase with Night and Index with Graphite side by side
- Game pages show descriptions, features, release details, Metacritic scores and minimum requirements when available from Steam or GOG
- Browse up to six screenshots full screen with the controller, keyboard or mouse
- The game page puts Play first and replaces recent sessions and weekly charts with game details, size and total play time
- Steam update status includes download progress, and Epic updates appear when the manifest reports them
- The online artwork setting now includes game information, saved for offline use and refreshed after seven days
- Vela automatically looks for missing covers on Wikipedia and then Bing when Steam and GOG have none
- Bing also supplies wide backgrounds when a game has none
- Vela remembers unsuccessful searches and tries again after three days, even across restarts
- Vela fades in over the desktop as the content rises into place
- Exit Vela, B on Home and the handoff to a game now fade out together in about 180 ms
- Switching the controller off and on uses the same fades, with no delay when motion is off
- The full screen turns opaque after the fade to keep text sharp
- Hold to close uses a centred vector button that follows your controller symbols

## 1.1.0

- Vela no longer pops up and vanishes: the room fades in over the desktop and the content rises into it, and it leaves the same way, also when the controller is switched off. Turning the controller back on meanwhile keeps it open
- Pictures that arrive late fade in, and every panel opens and closes at the same pace
- Change cover, in a game's options: covers found on Steam and GOG for any title you type, a picture from this PC, or the original. It works for every game and your choice stays
- Missing covers are found far more often: titles are compared without editions and signs, roman and normal numbers are equals, and newer Steam games are no longer left out
- Favorites are one press away: two tabs above the games on Home, Recent and Favorites, also on LT and RT
- An app can stand among your games, with a cover of its own, web apps such as YouTube included. Press X on an app on Home, or Y in the Apps screen
- The selected cover says which button opens its details
- In the Home menu, hold X on an open app to close it: the ring fills, and letting go earlier changes nothing
- The welcome guide can be quick: pick one of three ready looks, shown for real with your own games, and you are done. The full guide is still there for whoever wants to choose everything
- New game page: a large Play button and, below it, time played compared with your other games, the last four weeks, latest and longest sessions, size and installation date. For Steam games it also says when an update is waiting or running
- Carousel is the first Home layout and the one a new installation starts with; whoever chose another keeps it
- Index is a new layout: a calm list of names where the selected one always stays at the same height, with its cover beside it
- Showcase makes the selected cover clearly larger, Shelves dims the rows you are not on, Mosaic goes from the last game to the rest without ever leaving a hole
- Apps on Home have their own sign and take their colour only when selected, in a shape that suits each layout
- New themes: Dusk, Amber and Arcade are drawn again from zero, Paper is a light theme that rests the eyes, Forest is new, and Deep Sea has a softer light. The old Maestrale is now called Vela
- Themes are in one row that scrolls sideways
- Button symbols follow the last device you used: the controller's own while you play, keyboard symbols the moment you reach for the mouse or the keys
- Text is drawn sharp: the full screen no longer sits on a see-through window, and theme cards no longer shrink their text through a transform
- Focusing an app fills the room with its own colour, the same calm change as a game's art, so the Apps screen is never an empty black background
- Every icon redrawn in the same style as the logo: solid shapes, each with at most one slanted cut
- The welcome guide opens by asking your language: two buttons on screen, already on yours
- Every English and Italian text read again, and the stiff ones smoothed
- Text size, animations and language come first in Look, before themes and layouts
- In the welcome guide you can open a store that was found and scroll through all its games, with a clear way back
- A store opened in the welcome guide lists every game found for it, so the games on screen always match the number on its line
- Turning on "Open Vela when I turn on the controller" turns hiding on with it and says so below; turning it off leaves hiding alone
- Netflix, Twitch and the other web apps can be used with the arrows: a clear highlight moves to the nearest clickable thing, and A presses it
- In a web app, A presses Enter once the pad face was used, and clicks once the left stick moved the mouse
- The card before a web app now says just: use the arrows to move, or the left stick as a mouse
- The controller test shows both sticks and triggers moving live, with numbers that make drift visible, and buttons stay lit while you hold them
- "Close game" brings Vela up before the game's windows close, so the desktop never flashes between them
- A game that ends by itself brings Vela back as soon as its last window is gone, instead of seconds later
- Closing a Windows page, app or store page opened from Vela brings Vela back by itself
- Sound packs in "Sound and screen": cards for Vela, Wood, Glass, Retro and Deep, each playing a short preview as you move onto it; "Automatic" keeps the sound that suits the theme

## 1.0.1

- Games added by hand are recognised, so the sticks no longer move the mouse while you play, and play time and "Close game" work
- New switch in the Home button menu: use the controller as a mouse
- Cancel also stops a game that its store opens a moment later
- "Close game" checks that the game is really closed, and says so when it is not
- Once closed, Vela no longer moves the mouse from the background
- The mouse cursor stays hidden while you use the controller
- Sharp video covers on YouTube

## 1.0.0

Vela rebuilt from zero.

- Finds installed games from Steam, Epic Games, Xbox, GOG, Ubisoft, EA, Battle.net, Riot, Rockstar, Roblox and Minecraft
- Home button menu that opens over the game: resume, close, volume, sound output, brightness, open apps, power
- Eight themes and five home layouts
- Play time, weekly activity and latest sessions, kept on the PC
- YouTube, Netflix, Twitch, Spotify and more in full screen
- The controller becomes a mouse in Windows apps, with an on-screen keyboard
- Guided setup in six short steps
- English and Italian

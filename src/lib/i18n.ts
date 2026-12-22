// To add a language: copy `en`, translate the values, and list it in `languages`.
const en = {
  home: 'Home', library: 'Library', apps: 'Apps', activity: 'Activity', settings: 'Settings',
  play: 'Play', resume: 'Resume', open: 'Open', back: 'Back', details: 'Details', select: 'Select', search: 'Search', change: 'Change', cancel: 'Cancel', confirm: 'Confirm', more: 'Options', skip: 'Skip', next: 'Continue', close: 'Close', done: 'Done', on: 'On', off: 'Off', retry: 'Try again',
  quickMenu: 'Menu', filter: 'Filter',

  // home
  keepPlaying: 'Keep playing', allGames: 'All games', favorites: 'Favorites', yourApps: 'Your apps', thisWeek: 'This week', seeAll: 'See all', seeLibrary: 'Open library',
  neverPlayed: 'Not played yet', played: '{time} played', lastPlayed: 'last played {when}', today: 'today', yesterday: 'yesterday', daysAgo: '{n} days ago', weeksAgo: '{n} weeks ago', longAgo: 'a while ago',
  running: 'Playing now',
  noGames: 'No games here yet', noGamesText: 'Install a game from any store and it shows up here by itself. You can also add one by hand.', lookAgain: 'Look again', addGame: 'Add a game', getStore: 'Choose a store',

  // library
  all: 'All', hidden: 'Hidden', sortRecent: 'Recent', sortName: 'A to Z', sortTime: 'Most played', sortBy: 'Order', nothingFound: 'Nothing here', nothingFoundText: 'Try another filter or another word.', custom: 'Added by you', games: '{n} games', oneGame: '1 game', moreGames: '+{n} more',
  allStores: 'All stores', holdOn: 'A to adjust', holdOff: 'A when done',
  trophies: 'Your achievements', reviews: 'What players think', votes: '{n} reviews', recommended: 'Recommended', notRecommended: 'Not recommended', playedHours: '{n} hours played', news: 'Latest news', playersNow: '{n} playing now',
  tabPc: 'On this PC', tabInstall: 'To install', storeGroup: 'Store', emptyStore: 'No games from {store} here. Take the filter off to see the rest.', allHiddenText: 'Every game is hidden. Show them from the button above.', noMatchText: 'No game is called that. Try another word.',

  // game page
  timePlayed: 'Time played', lastTime: 'Last time', sessions: 'Sessions', size: 'Size on disk', measuring: 'Measuring…', unknown: 'Unknown', never: 'Never',
  favorite: 'Add to favorites', unfavorite: 'Remove from favorites', hide: 'Hide', unhide: 'Show again', remove: 'Remove from Vela', removed: 'Removed from Vela', hiddenToast: 'Hidden. Find it in Library, under Hidden.', shownToast: 'Back in your library', favoriteToast: 'Added to favorites', unfavoriteToast: 'Removed from favorites',
  uninstallGame: 'Uninstall', uninstallAsk: 'Uninstall {name}?', uninstallText: 'Frees up {size}. This deletes the game files from this PC.', uninstallEpic: 'The Epic Games library is open. Finish uninstalling there.', uninstallGog: 'The game’s page in GOG Galaxy is open. Finish uninstalling there.', uninstallCant: 'This game cannot be uninstalled from Vela. Use Windows Settings, or its store.',
  installGame: 'Install', installAsk: 'Install {name}?', installText: 'Its store opens on this game. The store does the installing.', installSteam: 'Steam is open on this game. Finish installing there.', installEpic: 'The Epic Games library is open on this game. Finish installing there.', installCant: 'This game cannot be installed from Vela. Use its store.',

  // launching
  starting: 'Starting {name}', startingText: 'The first start of the day can take a minute.', startingSlow: 'Still starting. If a store window asks something, use the left stick as a mouse.', otherOpen: '{name} is still open', otherOpenText: 'Playing two games at once is slow. Close it and start {name}? Save first.', closeAndPlay: 'Close and play', cantStart: '{name} did not start', cantStartText: 'Open its store once and check that the game is installed, then try again.',

  // quick menu
  backToHome: 'Vela Home', closeGame: 'Close game', closing: 'Closing…', closeAsk: 'Close {name}?', closeText: 'Save first: anything you have not saved will be lost.', stuck: '{name} is not answering', stuckText: 'It may be asking whether to save. You can go back and check, or force it to close.', forceClose: 'Force close', goBack: 'Go back', cantClose: '{name} is still open', cantCloseText: 'Windows did not let Vela close it. Go back to the game and close it from its own menu.',
  volume: 'Volume', muted: 'Muted', brightness: 'Brightness', soundOutput: 'Sound goes to', openWindows: 'Open apps', power: 'Power', sessionTime: 'You have been playing for {time}', performance: 'Performance', closeApp: 'Close app', processor: 'Processor', memory: 'Memory', graphics: 'Graphics', justStarted: 'You just started',
  padMouse: 'Use the controller as a mouse', padMouseText: 'Turn it off if the sticks move the pointer in a game',

  // power
  sleep: 'Sleep', sleepText: 'Wakes up quickly, right where you left off', restart: 'Restart', restartText: 'Good when something is acting up', shutdown: 'Turn off', shutdownText: 'Turns the PC off completely', exit: 'Exit Vela', exitText: 'Go to the Windows desktop', shutdownAsk: 'Turn off the PC?', restartAsk: 'Restart the PC?', powerAskText: 'Open games and apps will close. Save first.',

  // apps
  tvApps: 'Watch and listen', pcApps: 'On this PC', windowsDesktop: 'Windows desktop', pin: 'Put on Home', unpin: 'Take off Home', moveGame: 'Move on Home', moveGameNote: 'Choose its place among the covers', freeGame: 'Let it follow the most recent', freeGameNote: 'It stops keeping the place you gave it', freedToast: '{name} follows the most recent again', movingGame: 'Moving {name}', movingHow: 'Arrows to move · A to keep · B to cancel', changeCover: 'Change cover', coverNow: 'The cover it has now', searchTitle: 'Search by title', coverFromPc: 'Choose a picture from this PC', coverOriginal: 'Go back to the original', coverChanged: 'Cover changed', coverFailed: 'This picture could not be used', coversLooking: 'Looking on Steam and GOG…', coversNone: 'No covers with this title. Try a shorter one.', coversOff: 'Looking online is off: turn on “Covers and game information” in Settings, or choose a picture from this PC.', makeGame: 'Put among games', unmakeGame: 'Take off games', pinNote: 'In the row of apps under your games', makeGameNote: 'With a cover of its own, next to your games', unmadeGameToast: '{name} is no longer among your games', webApp: 'App', recentTab: 'Recent', holdClose: 'Hold to close', pinnedToast: '{name} is on your Home', unpinnedToast: '{name} is no longer on your Home', madeGameToast: '{name} is among your games', appHow: 'Your controller becomes a mouse', appArrows: 'Use the arrows to move, or the left stick as a mouse', howMove: 'Move the pointer', howClick: 'Click', howScroll: 'Scroll', howType: 'Type', howHome: 'Back to Vela', homeButton: 'Home', cantOpen: 'This app did not open', leftStick: 'Left stick', rightStick: 'Right stick',

  // activity
  weekTotal: 'in the last 7 days', moreThanBefore: '{time} more than last week', lessThanBefore: '{time} less than last week', sameAsBefore: 'Same as last week', mostPlayed: 'Most played', latest: 'Latest sessions', noPlay: 'Nothing played', countingFrom: 'From now on Vela counts your time day by day. Older hours come from your stores.', noActivity: 'Nothing to show yet', noActivityText: 'Play something and your time will show up here. It stays on this PC.', hoursShort: 'h', minutesShort: 'min', lessThanMinute: 'under 1 min', dayBars: 'Time played each day',

  // settings
  look: 'Personalise', controller: 'Controller', soundScreen: 'Sound and screen', stores: 'Games and stores', startup: 'Startup', thisPc: 'This PC', about: 'About',
  theme: 'Theme', layout: 'Home layout', textSize: 'Text size', textNormal: 'Normal', textLarge: 'Large', textHuge: 'Extra large', motion: 'Animations', motionFull: 'Full', motionSoft: 'Gentle', motionOff: 'None', language: 'Language', automatic: 'Automatic',
  buttons: 'Button symbols', rumble: 'Vibration', startupBlocked: 'Windows blocks it: turn Vela on in Settings > Apps > Startup', homeKey: 'Home button opens only Vela', homeKeyText: 'Stops Windows from opening the Xbox Game Bar with the same button.', testPad: 'Try your controller', testPadText: 'Press everything: what you have tried stays marked. The triggers make it vibrate.', testLeave: 'Hold to leave', testDone: '{n} of {all} buttons tried', testAll: 'Every button works', stickIdle: 'Turn it all the way round, then let go', stickGood: 'Centred', stickLoose: 'A little off centre', stickDrift: 'Moves by itself: {n}% off centre', padConnected: 'Connected', padMissing: 'No controller connected', padBattery: 'Battery {n}%', padHelp: 'Plug in the cable, or pair it in Bluetooth settings.',
  menuSounds: 'Menu sounds', soundPack: 'Sound style', onlineArt: 'Covers and game information', onlineArtText: 'Look online for artwork, screenshots and game details. Only the title or store ID is sent.', findGames: 'Look for new games', searching: 'Looking…', foundGames: 'Found {n} games', restoreHidden: 'Hidden games are in Library, under Hidden.', p_auto_d: 'Follows the theme', p_vela: 'Vela', p_vela_d: 'Soft and simple', p_wood: 'Wood', p_wood_d: 'Short dry knocks', p_glass: 'Glass', p_glass_d: 'High soft taps', p_deep: 'Deep', p_deep_d: 'Low round thuds',
  openLogin: 'Open Vela when Windows starts', openLoginText: 'Like turning on a console.', openPad: 'Open Vela when I turn on the controller', openPadText: 'Vela waits quietly in the background, and hides again when you turn the controller off.', hidePad: 'Hide Vela when I turn off the controller', hidePadText: 'Goes back to the desktop. Games stay open.',
  wifi: 'Internet and Wi-Fi', bluetooth: 'Bluetooth and controllers', display: 'TV and monitor', updates: 'Windows updates', storage: 'Storage space', uninstall: 'Uninstall games and apps', opensWindows: 'Opens Windows. Use the left stick as a mouse.',
  version: 'Version {v}', aboutText: 'Vela is free and open source. Your games, times and settings stay on this PC.', replayGuide: 'See the welcome guide again',

  // first run
  welcome: 'Your PC, as easy as a console', welcomeText: 'A minute to set things up and you are playing.', pressToStart: 'to start', orEnter: 'or the Enter key', padFound: 'Your controller is ready', padNone: 'Turn on your controller, or use the keyboard for now',
  scanTitle: 'Finding your games', scanDone: 'Your games are here', scanNone: 'No games installed yet', scanNoneText: 'No problem. Get a store below, or continue and do it later.', notInstalled: 'Not installed', get: 'Get it', scanText: 'We only look at what is already installed. No passwords needed.',
  howTitle: 'How do you want to start?', howText: 'You can change everything later, in Settings.', howQuick: 'Quick', howQuickText: 'Pick one of three looks, already made. Ten seconds.', howOwn: 'Make it yours', howOwnText: 'Choose colours, layout and when Vela opens, one step at a time.',
  readyTitle: 'Which one feels like yours?', readyText: 'Vela opens when you turn on the controller and hides when you turn it off.', r_classic: 'Classic', r_classic_d: 'One cover in the centre', r_showcase_d: 'Big picture, covers below', r_index_d: 'A list of game titles', r_grid_d: 'Big covers, all in sight',
  browseGames: 'Left and right to try the games',
  p_marimba: 'Marimba', p_marimba_d: 'Warm wooden bars', p_felt: 'Soft piano', p_felt_d: 'A piano with felt on the strings', p_drop: 'Drops', p_drop_d: 'Water, short and round', p_creamy: 'Creamy keyboard', p_creamy_d: 'Deep, round and muffled keys', p_pop: 'Bubble wrap', p_pop_d: 'Bubbles that pop', p_dial: 'Dial', p_dial_d: 'Dry clicks, like a camera ring', p_keys: 'Mechanical keyboard', p_keys_d: 'Crisp key clicks, no notes',
  soundTitle: 'Pick your sounds', browseSounds: 'Left and right to hear them',
  changeTheme: 'Change theme', changeLayout: 'Change Home layout', changeSounds: 'Change menu sounds',
  styleTitle: 'Pick your look', styleText: 'Move around and see it change. You can switch any time.', arrangeTitle: 'Arrange your Home', arrangeText: 'How do you want to see your games?',
  startTitle: 'When should Vela open?', startText: 'Pick what feels natural.', startLogin: 'When I turn on the PC', startLoginText: 'Just like a console', startPad: 'When I turn on the controller', startPadText: 'The PC stays as usual. Vela hides again when you turn it off.', startManual: 'Only when I open it', startManualText: 'From the desktop icon',
  learnTitle: 'One button to remember', learnText: 'The Home button, in the middle of your controller, opens the menu anywhere, even inside a game. Try it now.', learnKeyboard: 'On the keyboard: F1 here, Ctrl + Alt + Home inside a game.', learnDone: 'That is it. You are ready.', learnHold: 'Hold it to come straight back to Vela.', letsPlay: "Let's play",

  // themes and layouts
  t_maestrale: 'Vela', t_maestrale_d: 'Takes its colors from your games', t_abisso: 'Deep Sea', t_abisso_d: 'Light from far above', t_tramonto: 'Dusk', t_tramonto_d: 'The sky just after sunset', t_notte: 'Midnight', t_notte_d: 'Deep blue, like a console at night', t_nero: 'Black', t_nero_d: 'Pure black, for OLED screens', t_arte: 'Cover art', t_arte_d: 'The game’s picture fills the screen',
  l_showcase: 'Showcase', l_showcase_d: 'One big picture, your games below', l_shelves: 'Shelves', l_shelves_d: 'Rows of covers, sorted for you', l_mosaic: 'Mosaic', l_mosaic_d: 'The last game large, the others around it', l_carousel: 'Carousel', l_carousel_d: 'One cover at a time, front and center', l_index: 'Index', l_index_d: 'A calm list of names, the cover beside it',
  l_grand: 'Grand Carousel', l_grand_d: 'One huge cover, the game’s art fills the room', l_dock: 'Shelf', l_dock_d: 'The game’s picture above, one row of covers below', l_front: 'Front Row', l_front_d: 'Every game big, all in sight at once',

  // keyboard
  l_grid: 'Grid', l_grid_d: 'Big covers with the title below',
  prevGame: 'Previous game', nextGame: 'Next game',
  space: 'Space', typeHere: 'Type a name', kUndo: 'Undo', kCut: 'Cut', kCopy: 'Copy', kPaste: 'Paste', kAll: 'Select all', kUp: 'Move up', kAside: 'Look below', kBack: 'Bring the keyboard back', kDown: 'Move down', searchApps: 'Search your apps', appOptions: 'Options', noApps: 'No app with this name', rumbleHigh: 'High', rumbleMedium: 'Medium', rumbleLow: 'Low', rumbleOff: 'Off', symbols: 'Symbols', letters: 'Letters', erase: 'Erase',
  offline: 'No internet',
  updateWaiting: 'Update waiting', updating: 'Updating', upToDate: 'Up to date', gameUpdate: 'Updates', installedOn: 'Installed on {date}', otherThings: 'More',
  onDisk: 'On disk', releaseYear: 'Released', madeBy: 'By {name}', publishedBy: 'published by {name}', outOn: 'out {date}',
  wayPad: 'Controller', waySingle: 'Single player', wayCoop: 'Co-op', wayOnline: 'Online', wayLocal: 'Same screen',
  needCpu: 'Processor', needRam: 'Memory', needGpu: 'Graphics', needDisk: 'Free space', needOs: 'System',
  gameAbout: 'About this game', metacritic: 'Metacritic', gameStore: 'Store', openStore: 'Visit store page', requirements: 'Minimum requirements',
  screenshots: 'Screenshots', viewShot: 'View full screen', prevImage: 'Previous image', nextImage: 'Next image', readMore: 'Read more', scrollText: 'Scroll', gameLoading: 'Loading game details…',
  demoPeaks: 'Adventure|Carry the last lantern over the mountain pass. Follow old trails, relight the beacons and find shelter before the snow sets in.',
  demoCity: 'Action|Ride across the city after dark. Learn the shortcuts and make your last delivery before the first train leaves.',
  demoWaves: 'Exploration|Sail between islands, chart the reefs and bring a lost crew home. Watch the tides to find hidden inlets.',
  demoOrbit: 'Simulation|Keep a tiny space station alive. Grow food in orbit and use the next supply flight to build a new greenhouse.',
  demoTrack: 'Racing|Race the clock on gravel and snow. Tune your car between stages and chase the best time in the valley.',
  demoForest: 'Adventure|Restore an abandoned woodland village. Follow animal tracks to find seeds and watch the forest change with the seasons.',
  demoDunes: 'Racing|Race across a shifting desert. Use the wind to clear the dunes and reach the next checkpoint before the storm.',
  demoCards: 'Strategy|Build a deck of paper knights. Win allies and defend your castle in short tactical battles.',
  demoFeatures: 'Single-player, Full controller support, Online Co-op', demoNeeds: 'cpu=Intel Core i5-8400 / AMD Ryzen 5 1600|ram=8 GB|gpu=NVIDIA GTX 1060 / AMD RX 580|disk=50 GB|os=Windows 10', demoMinimum: 'Windows 10 or later · 8 GB RAM · 4 GB video memory',
};

export type Key = keyof typeof en;

const it: Record<Key, string> = {
  home: 'Home', library: 'Libreria', apps: 'App', activity: 'Attività', settings: 'Impostazioni',
  play: 'Gioca', resume: 'Riprendi', open: 'Apri', back: 'Indietro', details: 'Dettagli', select: 'Seleziona', search: 'Cerca', change: 'Cambia', cancel: 'Annulla', confirm: 'Conferma', more: 'Opzioni', skip: 'Salta', next: 'Continua', close: 'Chiudi', done: 'Fatto', on: 'Sì', off: 'No', retry: 'Riprova',
  quickMenu: 'Menu', filter: 'Filtro',

  keepPlaying: 'Continua a giocare', allGames: 'Tutti i giochi', favorites: 'Preferiti', yourApps: 'Le tue app', thisWeek: 'Questa settimana', seeAll: 'Vedi tutto', seeLibrary: 'Apri la libreria',
  neverPlayed: 'Mai giocato', played: '{time} di gioco', lastPlayed: 'ultima volta {when}', today: 'oggi', yesterday: 'ieri', daysAgo: '{n} giorni fa', weeksAgo: '{n} settimane fa', longAgo: 'tempo fa',
  running: 'In gioco ora',
  noGames: 'Qui non ci sono ancora giochi', noGamesText: 'Installa un gioco da qualsiasi negozio e comparirà qui da solo. Puoi anche aggiungerne uno a mano.', lookAgain: 'Cerca di nuovo', addGame: 'Aggiungi un gioco', getStore: 'Scegli un negozio',

  all: 'Tutti', hidden: 'Nascosti', sortRecent: 'Recenti', sortName: 'Dalla A alla Z', sortTime: 'Più giocati', sortBy: 'Ordine', nothingFound: 'Qui non c’è niente', nothingFoundText: 'Prova un altro filtro o un’altra parola.', custom: 'Aggiunti da te', games: '{n} giochi', oneGame: '1 gioco', moreGames: 'altri {n}',
  allStores: 'Tutti i negozi', holdOn: 'A per regolare', holdOff: 'A per finire',
  trophies: 'I tuoi obiettivi', reviews: 'Cosa ne pensano i giocatori', votes: '{n} recensioni', recommended: 'Consigliato', notRecommended: 'Non consigliato', playedHours: '{n} ore di gioco', news: 'Ultime novità', playersNow: '{n} ci giocano ora',
  tabPc: 'Sul PC', tabInstall: 'Da installare', storeGroup: 'Negozio', emptyStore: 'Qui non c’è niente da {store}. Togli il filtro per vedere il resto.', allHiddenText: 'Tutti i giochi sono nascosti. Mostrali dal pulsante in alto.', noMatchText: 'Nessun gioco si chiama così. Prova con un’altra parola.',

  timePlayed: 'Tempo di gioco', lastTime: 'Ultima volta', sessions: 'Partite', size: 'Spazio occupato', measuring: 'Calcolo…', unknown: 'Sconosciuto', never: 'Mai',
  favorite: 'Aggiungi ai preferiti', unfavorite: 'Togli dai preferiti', hide: 'Nascondi', unhide: 'Mostra di nuovo', remove: 'Togli da Vela', removed: 'Tolto da Vela', hiddenToast: 'Nascosto. Lo trovi in Libreria, alla voce Nascosti.', shownToast: 'Di nuovo nella libreria', favoriteToast: 'Aggiunto ai preferiti', unfavoriteToast: 'Tolto dai preferiti',
  uninstallGame: 'Disinstalla', uninstallAsk: 'Disinstallare {name}?', uninstallText: 'Libera {size}. I file del gioco vengono eliminati da questo PC.', uninstallEpic: 'La libreria di Epic Games è aperta. Finisci lì la disinstallazione.', uninstallGog: 'La pagina del gioco in GOG Galaxy è aperta. Finisci lì la disinstallazione.', uninstallCant: 'Questo gioco non si può disinstallare da Vela. Usa le Impostazioni di Windows, oppure il suo negozio.',
  installGame: 'Installa', installAsk: 'Installare {name}?', installText: 'Si apre il suo negozio sul gioco. L’installazione avviene lì.', installSteam: 'Steam è aperto sul gioco. Finisci lì l’installazione.', installEpic: 'La libreria di Epic Games è aperta sul gioco. Finisci lì l’installazione.', installCant: 'Questo gioco non si può installare da Vela. Usa il suo negozio.',

  starting: 'Avvio di {name}', startingText: 'Il primo avvio della giornata può richiedere un minuto.', startingSlow: 'Ancora un momento. Se una finestra chiede qualcosa, usa la levetta sinistra come mouse.', otherOpen: '{name} è ancora aperto', otherOpenText: 'Due giochi insieme vanno lenti. Lo chiudo e avvio {name}? Prima salva.', closeAndPlay: 'Chiudi e gioca', cantStart: '{name} non si è avviato', cantStartText: 'Apri una volta il suo negozio, controlla che il gioco sia installato e riprova.',

  backToHome: 'Home di Vela', closeGame: 'Chiudi il gioco', closing: 'Chiusura…', closeAsk: 'Chiudere {name}?', closeText: 'Prima salva: quello che non hai salvato andrà perso.', stuck: '{name} non risponde', stuckText: 'Forse sta chiedendo se vuoi salvare. Puoi tornare a controllare, oppure forzare la chiusura.', forceClose: 'Forza la chiusura', goBack: 'Torna a vedere', cantClose: '{name} è ancora aperto', cantCloseText: 'Windows non ha permesso a Vela di chiuderlo. Torna al gioco e chiudilo dal suo menu.',
  volume: 'Volume', muted: 'Muto', brightness: 'Luminosità', soundOutput: 'L’audio esce da', openWindows: 'App aperte', power: 'Spegni o sospendi', sessionTime: 'Stai giocando da {time}', performance: 'Prestazioni', closeApp: 'Chiudi l’app', processor: 'Processore', memory: 'Memoria', graphics: 'Grafica', justStarted: 'Hai appena iniziato',
  padMouse: 'Usa il controller come mouse', padMouseText: 'Spegnilo se nel gioco le levette muovono il puntatore',

  sleep: 'Sospendi', sleepText: 'Si riaccende subito, da dove eri rimasto', restart: 'Riavvia', restartText: 'Utile quando qualcosa fa i capricci', shutdown: 'Spegni', shutdownText: 'Spegne del tutto il PC', exit: 'Esci da Vela', exitText: 'Vai al desktop di Windows', shutdownAsk: 'Spegnere il PC?', restartAsk: 'Riavviare il PC?', powerAskText: 'Giochi e app aperti verranno chiusi. Prima salva.',

  tvApps: 'Guarda e ascolta', pcApps: 'Su questo PC', windowsDesktop: 'Desktop di Windows', pin: 'Metti nella Home', unpin: 'Togli dalla Home', moveGame: 'Sposta nella Home', moveGameNote: 'Scegli il suo posto tra le copertine', freeGame: 'Torna in ordine di gioco', freeGameNote: 'Non tiene più il posto che gli hai dato', freedToast: '{name} torna in ordine di gioco', movingGame: 'Sposti {name}', movingHow: 'Frecce per spostare · A per tenere · B per annullare', changeCover: 'Cambia copertina', coverNow: 'La copertina di adesso', searchTitle: 'Cerca per titolo', coverFromPc: 'Scegli un’immagine da questo PC', coverOriginal: 'Torna all’originale', coverChanged: 'Copertina cambiata', coverFailed: 'Questa immagine non si può usare', coversLooking: 'Cerco su Steam e GOG…', coversNone: 'Nessuna copertina con questo titolo. Provane uno più corto.', coversOff: 'La ricerca online è spenta: attiva “Copertine e informazioni sui giochi” nelle impostazioni, oppure scegli un’immagine da questo PC.', makeGame: 'Metti tra i giochi', unmakeGame: 'Togli dai giochi', pinNote: 'Nella riga delle app, sotto i giochi', makeGameNote: 'Con una sua copertina, accanto ai giochi', unmadeGameToast: '{name} non è più tra i giochi', webApp: 'App', recentTab: 'Recenti', holdClose: 'Tieni premuto per chiudere', pinnedToast: '{name} è nella tua Home', unpinnedToast: '{name} non è più nella Home', madeGameToast: '{name} è tra i tuoi giochi', appHow: 'Il controller diventa un mouse', appArrows: 'Usa le frecce per muoverti, oppure la levetta sinistra come mouse', howMove: 'Muovi il puntatore', howClick: 'Clic', howScroll: 'Scorri', howType: 'Scrivi', howHome: 'Torna a Vela', homeButton: 'Home', cantOpen: 'Questa app non si è aperta', leftStick: 'Levetta sinistra', rightStick: 'Levetta destra',

  weekTotal: 'negli ultimi 7 giorni', moreThanBefore: '{time} in più della settimana scorsa', lessThanBefore: '{time} in meno della settimana scorsa', sameAsBefore: 'Come la settimana scorsa', mostPlayed: 'I più giocati', latest: 'Ultime partite', noPlay: 'Nessuna partita', countingFrom: 'Da ora Vela conta giorno per giorno. Le ore di prima arrivano dai negozi.', noActivity: 'Ancora niente da mostrare', noActivityText: 'Gioca a qualcosa e qui vedrai il tuo tempo. Resta tutto su questo PC.', hoursShort: 'h', minutesShort: 'min', lessThanMinute: 'meno di 1 min', dayBars: 'Tempo di gioco giorno per giorno',

  look: 'Personalizza', controller: 'Controller', soundScreen: 'Audio e schermo', stores: 'Giochi e negozi', startup: 'Avvio', thisPc: 'Questo PC', about: 'Informazioni',
  theme: 'Tema', layout: 'Disposizione della Home', textSize: 'Dimensione del testo', textNormal: 'Normale', textLarge: 'Grande', textHuge: 'Molto grande', motion: 'Animazioni', motionFull: 'Tutte', motionSoft: 'Leggere', motionOff: 'Nessuna', language: 'Lingua', automatic: 'Automatica',
  buttons: 'Simboli dei tasti', rumble: 'Vibrazione', startupBlocked: 'Windows lo blocca: attiva Vela in Impostazioni > App > Avvio', homeKey: 'Il tasto Home apre solo Vela', homeKeyText: 'Evita che Windows apra la Xbox Game Bar con lo stesso tasto.', testPad: 'Prova il controller', testPadText: 'Premi tutto: quello che hai provato resta segnato. I grilletti lo fanno vibrare.', testLeave: 'Tieni premuto per uscire', testDone: '{n} tasti provati su {all}', testAll: 'Tutti i tasti funzionano', stickIdle: 'Falla girare tutta intorno, poi lasciala', stickGood: 'Centro preciso', stickLoose: 'Centro un po’ impreciso', stickDrift: 'Si muove da sola: {n}% fuori centro', padConnected: 'Collegato', padMissing: 'Nessun controller collegato', padBattery: 'Batteria {n}%', padHelp: 'Collega il cavo, oppure abbinalo nelle impostazioni Bluetooth.',
  menuSounds: 'Suoni dei menu', soundPack: 'Stile dei suoni', onlineArt: 'Copertine e informazioni sui giochi', onlineArtText: 'Cerca online immagini e dettagli. Vela invia solo il titolo o il codice del gioco nel negozio.', findGames: 'Cerca nuovi giochi', searching: 'Ricerca…', foundGames: 'Trovati {n} giochi', restoreHidden: 'I giochi nascosti sono in Libreria, alla voce Nascosti.', p_auto_d: 'Segue il tema', p_vela: 'Vela', p_vela_d: 'Delicati e semplici', p_wood: 'Legno', p_wood_d: 'Colpetti asciutti', p_glass: 'Vetro', p_glass_d: 'Tocchi alti e soffici', p_deep: 'Profondo', p_deep_d: 'Tonfi bassi e rotondi',
  openLogin: 'Apri Vela all’avvio di Windows', openLoginText: 'Come accendere una console.', openPad: 'Apri Vela quando accendo il controller', openPadText: 'Vela aspetta in silenzio in sottofondo e si nasconde quando spegni il controller.', hidePad: 'Nascondi Vela quando spengo il controller', hidePadText: 'Torna il desktop. I giochi restano aperti.',
  wifi: 'Internet e Wi-Fi', bluetooth: 'Bluetooth e controller', display: 'TV e monitor', updates: 'Aggiornamenti di Windows', storage: 'Spazio su disco', uninstall: 'Disinstalla giochi e app', opensWindows: 'Si apre Windows. Usa la levetta sinistra come mouse.',
  version: 'Versione {v}', aboutText: 'Vela è gratuita e open source. Giochi, tempi e impostazioni restano su questo PC.', replayGuide: 'Rivedi la guida iniziale',

  welcome: 'Il tuo PC, facile come una console', welcomeText: 'Un minuto per sistemare tutto e si gioca.', pressToStart: 'per iniziare', orEnter: 'o il tasto Invio', padFound: 'Il controller è pronto', padNone: 'Accendi il controller, oppure per ora usa la tastiera',
  scanTitle: 'Cerco i tuoi giochi', scanDone: 'Ecco i tuoi giochi', scanNone: 'Nessun gioco installato, per ora', scanNoneText: 'Nessun problema. Scarica un negozio qui sotto, oppure continua e fallo dopo.', notInstalled: 'Non installato', get: 'Scarica', scanText: 'Guardiamo solo quello che è già installato. Non serve nessuna password.',
  howTitle: 'Come vuoi cominciare?', howText: 'Puoi cambiare tutto dopo, nelle impostazioni.', howQuick: 'Veloce', howQuickText: 'Scegli fra tre stili già pronti. Dieci secondi.', howOwn: 'Su misura', howOwnText: 'Scegli colori, disposizione e quando si apre Vela, un passo alla volta.',
  readyTitle: 'Quale senti più tuo?', readyText: 'Vela si apre quando accendi il controller e si nasconde quando lo spegni.', r_classic: 'Classico', r_classic_d: 'Una copertina al centro', r_showcase_d: 'Immagine grande e copertine sotto', r_index_d: 'I titoli in elenco', r_grid_d: 'Copertine grandi, tutte in vista',
  browseGames: 'Destra e sinistra per provare i giochi',
  p_marimba: 'Marimba', p_marimba_d: 'Barrette di legno, calde', p_felt: 'Pianoforte morbido', p_felt_d: 'Con il feltro sulle corde', p_drop: 'Gocce', p_drop_d: 'Acqua, corte e tonde', p_creamy: 'Tastiera cremosa', p_creamy_d: 'Tasti profondi, tondi e ovattati', p_pop: 'Pluriball', p_pop_d: 'Bollicine che scoppiano', p_dial: 'Ghiera', p_dial_d: 'Scatti secchi, come su una macchina fotografica', p_keys: 'Tastiera meccanica', p_keys_d: 'Clic nitidi, senza note',
  soundTitle: 'Scegli i suoni', browseSounds: 'Destra e sinistra per sentirli',
  changeTheme: 'Cambia tema', changeLayout: 'Cambia disposizione', changeSounds: 'Cambia i suoni dei menu',
  styleTitle: 'Scegli il tuo stile', styleText: 'Spostati e guardalo cambiare. Puoi cambiarlo quando vuoi.', arrangeTitle: 'Sistema la tua Home', arrangeText: 'Come vuoi vedere i tuoi giochi?',
  startTitle: 'Quando si apre Vela?', startText: 'Scegli quello che ti viene naturale.', startLogin: 'Quando accendo il PC', startLoginText: 'Proprio come una console', startPad: 'Quando accendo il controller', startPadText: 'Il PC resta quello di sempre. Vela si nasconde quando lo spegni.', startManual: 'Solo quando la apro io', startManualText: 'Dall’icona sul desktop',
  learnTitle: 'Un solo tasto da ricordare', learnText: 'Il tasto Home, al centro del controller, apre il menu ovunque, anche dentro un gioco. Provalo adesso.', learnKeyboard: 'Da tastiera: F1 qui, Ctrl + Alt + Home dentro un gioco.', learnDone: 'Tutto qui. Sei pronto.', learnHold: 'Tienilo premuto per tornare subito a Vela.', letsPlay: 'Si gioca',

  t_maestrale: 'Vela', t_maestrale_d: 'Prende i colori dai tuoi giochi', t_abisso: 'Fondale', t_abisso_d: 'La luce arriva da lontano', t_tramonto: 'Crepuscolo', t_tramonto_d: 'Il cielo appena dopo il tramonto', t_notte: 'Blu notte', t_notte_d: 'Blu profondo, come una console di sera', t_nero: 'Nero', t_nero_d: 'Nero puro, per schermi OLED', t_arte: 'Copertina', t_arte_d: 'L’immagine del gioco riempie lo schermo',
  l_showcase: 'Vetrina', l_showcase_d: 'Una grande immagine e sotto i giochi', l_shelves: 'Scaffali', l_shelves_d: 'File di copertine già in ordine', l_mosaic: 'Mosaico', l_mosaic_d: 'L’ultimo gioco in grande, gli altri intorno', l_carousel: 'Giostra', l_carousel_d: 'Una copertina alla volta, al centro', l_index: 'Indice', l_index_d: 'Un elenco di nomi, la copertina accanto',
  l_grand: 'Giostra grande', l_grand_d: 'Una copertina enorme, il gioco riempie la stanza', l_dock: 'Scaffale', l_dock_d: 'L’immagine del gioco sopra, una riga di copertine sotto', l_front: 'Prima fila', l_front_d: 'Ogni gioco in grande, tutti in vista insieme',

  l_grid: 'Griglia', l_grid_d: 'Copertine grandi con il titolo sotto',
  prevGame: 'Gioco precedente', nextGame: 'Gioco successivo',
  space: 'Spazio', typeHere: 'Scrivi un nome', kUndo: 'Annulla', kCut: 'Taglia', kCopy: 'Copia', kPaste: 'Incolla', kAll: 'Seleziona tutto', kUp: 'Sposta in alto', kAside: 'Guarda sotto', kBack: 'Riprendi la tastiera', kDown: 'Sposta in basso', searchApps: 'Cerca tra le app', appOptions: 'Opzioni', noApps: 'Nessuna app con questo nome', rumbleHigh: 'Alta', rumbleMedium: 'Media', rumbleLow: 'Bassa', rumbleOff: 'Spenta', symbols: 'Simboli', letters: 'Lettere', erase: 'Cancella',
  offline: 'Niente internet',
  updateWaiting: 'Aggiornamento in attesa', updating: 'In aggiornamento', upToDate: 'Aggiornato', gameUpdate: 'Aggiornamenti', installedOn: 'Installato il {date}', otherThings: 'Altro',
  onDisk: 'Su disco', releaseYear: 'Uscita', madeBy: 'Di {name}', publishedBy: 'pubblicato da {name}', outOn: 'uscita: {date}',
  wayPad: 'Controller', waySingle: 'Giocatore singolo', wayCoop: 'Cooperativa', wayOnline: 'Online', wayLocal: 'Stesso schermo',
  needCpu: 'Processore', needRam: 'Memoria', needGpu: 'Scheda video', needDisk: 'Spazio libero', needOs: 'Sistema',
  gameAbout: 'Informazioni sul gioco', metacritic: 'Metacritic', gameStore: 'Negozio', openStore: 'Vai alla pagina del negozio', requirements: 'Requisiti minimi',
  screenshots: 'Immagini', viewShot: 'A tutto schermo', prevImage: 'Immagine precedente', nextImage: 'Immagine successiva', readMore: 'Leggi tutto', scrollText: 'Scorri', gameLoading: 'Carico le informazioni sul gioco…',
  demoPeaks: 'Avventura|Porta l’ultima lanterna oltre il passo. Segui i vecchi sentieri, riaccendi i fuochi e trova riparo prima che arrivi la neve.',
  demoCity: 'Azione|Attraversa la città di notte. Impara le scorciatoie e completa l’ultima consegna prima che parta il primo treno.',
  demoWaves: 'Esplorazione|Naviga tra le isole, traccia la mappa degli scogli e riporta a casa un equipaggio disperso. Segui le maree per scoprire baie nascoste.',
  demoOrbit: 'Simulazione|Tieni in vita una piccola stazione spaziale. Coltiva ortaggi in orbita e costruisci una nuova serra con i prossimi rifornimenti.',
  demoTrack: 'Corse|Sfida il cronometro su sterrato e neve. Regola l’auto tra una tappa e l’altra e punta al miglior tempo della valle.',
  demoForest: 'Avventura|Ricostruisci un villaggio abbandonato. Segui le tracce degli animali per trovare semi e osserva il bosco cambiare con le stagioni.',
  demoDunes: 'Corse|Attraversa il deserto a tutta velocità. Sfrutta il vento per saltare le dune e raggiungi il traguardo prima della tempesta.',
  demoCards: 'Strategia|Crea un mazzo di cavalieri di carta. Conquista alleati e difendi il castello in brevi battaglie tattiche.',
  demoFeatures: 'Giocatore singolo, Supporto completo per il controller, Cooperativa online', demoNeeds: 'cpu=Intel Core i5-8400 / AMD Ryzen 5 1600|ram=8 GB|gpu=NVIDIA GTX 1060 / AMD RX 580|disk=50 GB|os=Windows 10', demoMinimum: 'Windows 10 o successivo · 8 GB di RAM · 4 GB di memoria video',
};

export const languages = { en, it };
export const languageNames = { en: 'English', it: 'Italiano' };

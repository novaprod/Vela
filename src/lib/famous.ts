// The games in the films. Their pictures are never part of Vela: like in the
// real thing, they are shown straight from the store that owns them.
const STORE = 'https://shared.steamstatic.com/';
const art = (app: number, file: string) => `${STORE}store_item_assets/steam/apps/${app}/${file}`;

// title, source, number in the Steam store, colour, hours, days since last played, not installed
const LIST: [string, string, number, string, number, number, boolean?][] = [
  ['ELDEN RING', 'steam', 1245620, '232 178 84', 128, 0],
  ['Grand Theft Auto V', 'rockstar', 271590, '122 200 120', 214, 1],
  ['Cyberpunk 2077', 'gog', 1091500, '252 226 60', 86, 2],
  ['Marvel’s Spider-Man', 'epic', 1817070, '232 62 62', 41, 3],
  ['Forza Horizon 5', 'xbox', 1551360, '255 110 170', 63, 5],
  ['Red Dead Redemption 2', 'rockstar', 1174180, '226 60 44', 97, 7],
  ['The Witcher 3', 'gog', 292030, '200 90 70', 152, 9],
  ['Hogwarts Legacy', 'epic', 990080, '214 170 96', 38, 12],
  ['God of War', 'steam', 1593500, '150 190 214', 34, 15],
  ['Assassin’s Creed Valhalla', 'ubisoft', 2208920, '120 180 210', 71, 18],
  ['EA SPORTS FC 25', 'ea', 2669320, '90 230 150', 45, 20],
  ['Baldur’s Gate 3', 'steam', 1086940, '214 150 90', 119, 24],
  ['Minecraft Dungeons', 'xbox', 1672970, '240 150 70', 8, 30],
  ['It Takes Two', 'ea', 1426210, '244 160 90', 14, 34],
  ['Resident Evil 4', 'steam', 2050650, '210 60 50', 22, 38],
  ['Hades', 'epic', 1145360, '240 80 60', 57, 40],
  ['Sea of Thieves', 'xbox', 1172620, '80 210 190', 29, 44],
  ['Stardew Valley', 'steam', 413150, '120 200 240', 80, 47],
  ['Fall Guys', 'epic', 1097150, '255 120 200', 12, 50],
  ['Rocket League', 'epic', 252950, '80 150 250', 233, 53],
  ['The Last of Us Part I', 'steam', 1888930, '150 170 130', 17, 56],
  ['Halo Infinite', 'xbox', 1240440, '120 190 120', 25, 60],
  ['Far Cry 5', 'ubisoft', 552520, '230 150 80', 31, 64],
  ['STAR WARS Jedi: Fallen Order', 'ea', 1172380, '110 180 240', 19, 70],
  ['DOOM Eternal', 'steam', 782330, '240 90 40', 26, 74],
  ['Hollow Knight', 'steam', 367520, '150 190 230', 48, 80],
  ['Portal 2', 'steam', 620, '90 180 240', 11, 90],
  ['Skyrim', 'steam', 489830, '180 190 200', 310, 95],
  ['Cuphead', 'gog', 268910, '240 180 90', 16, 100],
  ['Terraria', 'steam', 105600, '110 200 120', 66, 110],
  ['Apex Legends', 'ea', 1172470, '230 70 60', 0, 0, true],
  ['God of War Ragnarök', 'steam', 2322010, '120 180 220', 0, 0, true],
  ['Sekiro', 'steam', 814380, '230 110 70', 0, 0, true],
  ['Assassin’s Creed Odyssey', 'ubisoft', 812140, '230 180 90', 0, 0, true],
  ['Horizon Forbidden West', 'epic', 2420110, '230 100 90', 0, 0, true],
  ['Hades II', 'steam', 1145350, '120 220 150', 0, 0, true],
];

export const famous = LIST.map(([title, source, app, color, hours, ago, missing]) => ({
  title, source, color, hours, ago, installed: !missing,
  cover: art(app, 'library_600x900_2x.jpg'), hero: art(app, 'library_hero.jpg'), logo: art(app, 'logo.png'),
}));

/** The one game whose own page is opened, with what its store says of it. */
const badge = (id: string) => `${STORE}community_assets/images/apps/1245620/${id}.jpg`;
const italian = new URLSearchParams(location.search).get('lang') === 'it';
export const page = {
  details: {
    short: italian ? 'Un mondo aperto di rovine, castelli e boss che non perdonano. Vai dove vuoi, a piedi o a cavallo.' : 'An open world of ruins, castles and bosses that do not forgive. Go anywhere, on foot or on horseback.', about: '',
    developers: ['FromSoftware'], publishers: ['Bandai Namco'], genres: italian ? ['Azione', 'GDR'] : ['Action', 'RPG'], features: italian ? ['Giocatore singolo', 'Cooperativa online', 'Obiettivi', 'Supporto completo per il controller'] : ['Single-player', 'Online co-op', 'Achievements', 'Full controller support'],
    release: '2022-02-24', score: 94, minimum: '', needs: [], link: '',
    screenshots: ['943bf6fe62352757d9070c1d33e50b92fe8539f1', 'dcdac9e4b26ac0ee5248bfd2967d764fd00cdb42', '3c41384a24d86dddd58a8f61db77f9dc0bfda8b5', 'e0316c76f8197405c1312d072b84331dd735d60b', 'ef61b771ee6b269b1f0cb484233e07a0bfb5f81b', 'b1b91299d7e4b94201ac840aa64de54d9f5cb7f3'].map((id) => art(1245620, `ss_${id}.1920x1080.jpg`)),
  },
  live: {
    players: 0, verdict: '', positive: null, votes: 0, reviews: [], news: [],
    trophies: {
      done: 19, total: 42,
      list: [['Elden Lord', 'e50726be4aca4d2b1f5f14d36859fc8e6f710097'], ['Shardbearer Godrick', '1e230f1a87d7139e854c47e52337f9d50856ac64'], ['Shardbearer Radahn', 'f5f1f41ef749459d9ac45750cd1f069d05fe1dd8'], ['Age of the Stars', '7e7369bceba13739025766a72560fe9ce7ac56c9'], ['Lord of Frenzied Flame', '230fc53f4bc2d9bf39be031cc198be81508a9c47'], ['Elden Ring', '1cb1fe89084e822bd7d9ad4df66bc7f917995b38']].map(([name, id], n) => ({ name, text: '', done: n < 4, picture: badge(id) })),
    },
  },
};

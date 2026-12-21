// The presentation films. They are recorded to files and are not part of the app.
export const FILMS = [
  { id: 'trailer', tall: false }, { id: 'short', tall: false }, { id: 'couch', tall: false }, { id: 'reddit', tall: false }, { id: 'page', tall: false },
  { id: 'switch', tall: true }, { id: 'quiz', tall: true }, { id: 'steps', tall: true }, { id: 'hands', tall: true },
  { id: 'free', tall: true }, { id: 'tour', tall: true },
] as const;
export type FilmId = (typeof FILMS)[number]['id'];

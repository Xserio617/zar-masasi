// The steps of closeness and mood. The engine has the same ones in `bonds.rs`.

export const closenessOf = (points: number) =>
  points <= -60 ? 'hate' : points <= -20 ? 'cold' : points < 20 ? 'new' : points < 40 ? 'warm' : points < 70 ? 'friend' : 'dear'

export const moodOf = (points: number) => (points <= 20 ? 'broken' : points <= 40 ? 'sad' : points < 65 ? 'calm' : 'happy')

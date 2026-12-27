import positions from '../assets/tiles.json'
import sheet from '../assets/tiles.png'

export const TILE = 32
const places = positions as unknown as Record<string, [x: number, y: number, height: number]>

export const placeOf = (name: string) => places[name]
export const hasIcon = (name: string) => name in places

const image = new Image()
image.src = sheet
export const loaded = new Promise<HTMLImageElement>((done) => image.addEventListener('load', () => done(image)))
export { sheet }

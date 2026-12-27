import positions from '../assets/tiles.json'
import sheet from '../assets/tiles.png'
import items from '../assets/items.json'
import itemSheet from '../assets/items.webp'

export const TILE = 32
const places = positions as unknown as Record<string, [x: number, y: number, height: number]>

export const placeOf = (name: string) => places[name]

/** Pictures of items lie on a sheet of their own, eight in a row. */
export const ITEM_COLUMNS = 8
export const itemOf = (name: string) => (items as unknown as Record<string, [column: number, row: number]>)[name]
export { itemSheet }

const image = new Image()
image.src = sheet
export const loaded = new Promise<HTMLImageElement>((done) => image.addEventListener('load', () => done(image)))
export { sheet }

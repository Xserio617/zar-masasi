import positions from '../assets/tiles.json'
import sheet from '../assets/tiles.png'

export const TILE = 32
export { sheet }

export function tileAt(name: string): [number, number] | undefined {
  return (positions as unknown as Record<string, [number, number]>)[name]
}

const image = new Image()
image.src = sheet
export const loaded = new Promise<HTMLImageElement>((done) => image.addEventListener('load', () => done(image)))

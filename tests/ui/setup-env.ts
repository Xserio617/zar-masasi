import { clearMocks } from '@tauri-apps/api/mocks'
import { afterEach } from 'vitest'

HTMLCanvasElement.prototype.getContext = () => null
afterEach(clearMocks)

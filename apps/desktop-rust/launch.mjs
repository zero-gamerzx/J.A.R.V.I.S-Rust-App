import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

if (process.platform !== 'win32' || !process.env.LOCALAPPDATA) {
  throw new Error('The native release requires Windows.')
}

const exe = fileURLToPath(new URL('./target/release/jarvis-probe.exe', import.meta.url))
const data = join(process.env.LOCALAPPDATA, 'JarvisNative', 'data')
const profile = join(data, 'profile.json')
mkdirSync(data, { recursive: true })

const env = {
  ...process.env,
  LOCALAPPDATA: data,
  ICED_BACKEND: 'wgpu',
  WGPU_BACKEND: 'vulkan',
  ICED_PRESENT_MODE: 'vsync',
}
delete env.PROBE_OUT
delete env.SHELL_EPHEMERAL

function run(...args) {
  const result = spawnSync(exe, [...args, '--profile', profile], { env, stdio: 'inherit' })
  if (result.error) throw result.error
  if (result.status !== 0) process.exit(result.status ?? 1)
}

if (!existsSync(profile)) {
  run('--import-copy', fileURLToPath(new URL('./empty-profile.json', import.meta.url)))
}
run('--shell')

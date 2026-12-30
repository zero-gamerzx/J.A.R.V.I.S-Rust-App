
const enc = (v, stack = []) => {
  if (v === undefined) return { $undefined: true }
  if (typeof v === 'number') {
    if (Number.isNaN(v)) return { $num: 'NaN' }
    if (!Number.isFinite(v)) return { $num: v > 0 ? 'Infinity' : '-Infinity' }
    if (Object.is(v, -0)) return { $num: '-0' }
    return v
  }
  // Strings JS split inside a surrogate pair are not valid Unicode: keep their code units.
  if (typeof v === 'string' && !v.isWellFormed()) return { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
  if (typeof v === 'bigint') return { $bigint: String(v) }
  if (typeof v === 'function') return { $function: v.name }
  if (typeof v === 'symbol') return { $symbol: String(v.description) }
  if (v === null || typeof v !== 'object') return v
  if (stack.includes(v)) return { $cycle: true }
  const next = [...stack, v]
  if (Array.isArray(v)) return v.map(x => enc(x, next))
  if (typeof Buffer !== 'undefined' && Buffer.isBuffer(v)) return { $buffer: [...v] }
  if (v instanceof Uint8Array) return { $bytes: [...v] }
  if (ArrayBuffer.isView(v) && !(v instanceof DataView)) return { $typed: { kind: v.constructor.name, values: [...v].map(x => enc(x, next)) } }
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [enc(k, next), enc(x, next)]) }
  if (v instanceof Set) return { $set: [...v].map(x => enc(x, next)) }
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() }
  if (v instanceof RegExp) return { $regexp: { source: v.source, flags: v.flags } }
  if (v instanceof Error) return { $error: v.message }
  const plain = Object.fromEntries(Object.keys(v).map(k => [k, enc(v[k], next)]))
  return looksLikeMarker(plain) ? { $object: plain } : plain
}
const MARKERS = ['$undefined', '$num', '$bigint', '$utf16', '$map', '$set', '$date', '$regexp', '$bytes', '$buffer', '$typed', '$object']
const looksLikeMarker = (v) => {
  const keys = Object.keys(v)
  return keys.length === 1 && MARKERS.includes(keys[0])
}
const dec = (v) => {
  if (Array.isArray(v)) return v.map(dec)
  if (v === null || typeof v !== 'object') return v
  if (!looksLikeMarker(v)) return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, dec(x)]))
  if ('$object' in v) return Object.fromEntries(Object.entries(v.$object).map(([k, x]) => [k, dec(x)]))
  if ('$undefined' in v) return undefined
  if ('$num' in v) return Number(v.$num)
  if ('$bigint' in v) return BigInt(v.$bigint)
  if ('$utf16' in v) {
    let text = ''
    for (let i = 0; i < v.$utf16.length; i += 8192)
      text += String.fromCharCode(...v.$utf16.slice(i, i + 8192))
    return text
  }
  if ('$map' in v) return new Map(v.$map.map(([k, x]) => [dec(k), dec(x)]))
  if ('$set' in v) return new Set(v.$set.map(dec))
  if ('$date' in v) return new Date(v.$date)
  if ('$regexp' in v) {
    const r = v.$regexp
    if (typeof r !== 'string') return new RegExp(r.source, r.flags)
    const end = r.lastIndexOf('/')
    return new RegExp(r.slice(1, end), r.slice(end + 1))
  }
  if ('$bytes' in v) return Uint8Array.from(v.$bytes)
  if ('$typed' in v) return globalThis[v.$typed.kind].from(v.$typed.values.map(dec))
  return Buffer.from(v.$buffer)
}
const canon = (v, sort) => {
  if (Array.isArray(v)) return v.map(x => canon(x, sort))
  if (v === null || typeof v !== 'object') return v
  const keys = Object.keys(v)
  if (sort) keys.sort()
  return Object.fromEntries(keys.map(k => [k, canon(v[k], sort)]))
}
const same = (a, b, sort = false) => JSON.stringify(canon(a, sort)) === JSON.stringify(canon(b, sort))


const errorType = (e) => {
  if (!(e instanceof Error)) return 'Error'
  const name = e.constructor?.name
  return name && name !== 'Error' ? name : (typeof e.name === 'string' && e.name ? e.name : 'Error')
}
const BUILT_IN_ERRORS = ['Error', 'TypeError', 'RangeError', 'SyntaxError', 'ReferenceError', 'URIError', 'EvalError', 'AggregateError']
// A WebAssembly trap is how a Rust panic reaches JS under wasm32 (panic=abort).
const isPanic = (e) => e?.code === 'RUST_PANIC' || (typeof WebAssembly !== 'undefined' && e instanceof WebAssembly.RuntimeError) || String(e?.message ?? '').startsWith('Rust panic:')
// What a throw says, as a recording can hold it: JSON has no room for a lone surrogate (serde_json
// refuses one), and a port's message is a Rust String, which has none, so each becomes U+FFFD, as
// the Java driver's `message` does. A V8 message quotes what it was given (a `RegExp` built from a
// string split by code units), so an original's message can hold one.
const thrownMessage = (e) => {
  const message = String(e?.message ?? e)
  return message.isWellFormed() ? message : message.toWellFormed()
}
const portThrown = (e) => {
  const message = thrownMessage(e)
  return { error: isPanic(e) && !message.startsWith('Rust panic:') ? `Rust panic: ${message}` : message, error_type: e instanceof Error && e.name ? e.name : 'Error' }
}
// The nearest built-in class a class of the original's own extends, when that is not `Error`
// (`class ParseError extends SyntaxError` gives `SyntaxError`): a port can throw that one.
const errorBase = (e) => {
  if (!(e instanceof Error) || BUILT_IN_ERRORS.includes(errorType(e))) return undefined
  for (let p = Object.getPrototypeOf(e); p; p = Object.getPrototypeOf(p)) {
    const name = BUILT_IN_ERRORS.find(n => globalThis[n]?.prototype === p)
    if (name) return name === 'Error' ? undefined : name
  }
  return undefined
}
// What the original threw, as a recording keeps it.
const thrownRecord = (e) => {
  const base = errorBase(e)
  return { error: thrownMessage(e), error_type: errorType(e), ...(base ? { error_base: base } : {}) }
}
// Whether the port's error class `got` agrees with the recorded `want` (absent in old recordings),
// or with `base`, the built-in class `want` extends (absent in recordings from before it was kept).
const errorTypeOk = (want, got, base) => want === undefined || (BUILT_IN_ERRORS.includes(want) ? got === want : got === 'Error' || got === want || (base !== undefined && got === base))


const captureStdout = () => {
  const stream = process.stdout
  const original = stream.write
  let text = ''
  stream.write = function (chunk, encoding, callback) {
    text += typeof chunk === 'string' ? chunk : Buffer.from(chunk).toString(typeof encoding === 'string' ? encoding : 'utf8')
    const done = typeof encoding === 'function' ? encoding : callback
    if (typeof done === 'function') done()
    return true
  }
  // Node prints a lone surrogate as U+FFFD, and JSON has no room for one: the text is kept as the
  // program prints it, as `thrownMessage` keeps a message.
  return () => { stream.write = original; return text.isWellFormed() ? text : text.toWellFormed() }
}
const encodeArgs = (args) => args.map(a => enc(a))
// The encoded arguments after the call when they are not what they were before it.
const changedArgs = (before, args) => {
  const after = encodeArgs(args)
  return JSON.stringify(after) === before ? undefined : after
}


const withoutAccessors = (v, stack = []) => {
  if (v === null || typeof v !== 'object') return v
  if (stack.includes(v)) return { $cycle: true }
  const next = [...stack, v]
  if (Array.isArray(v)) return v.map(x => withoutAccessors(x, next))
  if (v instanceof Map) return new Map([...v].map(([k, x]) => [withoutAccessors(k, next), withoutAccessors(x, next)]))
  if (v instanceof Set) return new Set([...v].map(x => withoutAccessors(x, next)))
  if (ArrayBuffer.isView(v) || v instanceof Date || v instanceof RegExp || v instanceof Error) return v
  return Object.fromEntries(Object.keys(v).map(k => {
    const d = Object.getOwnPropertyDescriptor(v, k)
    return [k, d && 'value' in d ? withoutAccessors(d.value, next) : { $accessor: true }]
  }))
}


const pinCase = (() => {
  const now = process.env.RUST_ANYTHING_NOW_MS
  if (now === undefined) return () => {}
  const nowMs = Number(now)
  const seed = Number(process.env.RUST_ANYTHING_SEED ?? 0) >>> 0
  let state = seed
  const RealDate = Date
  class PinnedDate extends RealDate {
    constructor(...args) { super(...(args.length === 0 ? [nowMs] : args)) }
    static now() { return nowMs }
    static [Symbol.hasInstance](v) { return v instanceof RealDate }
  }
  globalThis.Date = new Proxy(PinnedDate, { apply: () => new RealDate(nowMs).toString() })
  Math.random = () => {
    state = (state + 0x6D2B79F5) >>> 0
    let t = state
    t = Math.imul(t ^ (t >>> 15), t | 1)
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61)
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  return (index) => {
    state = seed
    process.env.RUST_ANYTHING_CASE = String(index)
  }
})()


import { createHash } from 'node:crypto'
import { appendFileSync, readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'

const [inputsPath, outPath] = process.argv.slice(2)
const inputs = JSON.parse(readFileSync(inputsPath, 'utf8'))
const modules = new Map()
const progress = process.env.RUST_ANYTHING_PROGRESS
writeFileSync(outPath, '')
const lines = { push: line => appendFileSync(outPath, `${line}\n`) }
// What one call did, as a recorded step: `{ ok }` or `{ error }`. `undefined` means `enc` could not
// encode the result: that is a limit of this recorder, not something the original did, so the case
// is left out and `record` lists it as one it could not record (`NOT_ENCODED`), as the Go, Java,
// Kotlin, PHP and C# drivers do. Recording the codec's own error would make the port throw where
// the original returned a value.
const callRecord = async (call) => {
  let value
  try {
    value = await call()
  }
  catch (error) {
    return thrownRecord(error)
  }
  try {
    return { ok: enc(value) }
  }
  catch {
    return undefined
  }
}
// A class scenario: construct, then call each method in turn; every step's result is recorded.
const fieldsOf = (instance, ignore = []) => {
  try {
    const fields = withoutAccessors(instance)
    if (Object.getPrototypeOf(fields) === Object.prototype) for (const k of ignore) delete fields[k]
    const text = JSON.stringify(enc(fields))
    return text.length <= 20000 ? JSON.parse(text) : { $sha256: createHash('sha256').update(text).digest('hex') }
  }
  catch {
    return null
  }
}
const runScenario = async (Class, c) => {
  const results = []
  let state
  let instance
  try {
    instance = new Class(...c.ctor.map(dec))
    results.push({ ok: true })
  }
  catch (error) {
    results.push(thrownRecord(error))
    return { results, state }
  }
  for (const [i, call] of c.calls.entries()) {
    if (c.snapshot === i) state = fieldsOf(instance, c.ignore)
    const step = await callRecord(() => instance[call.method](...call.args.map(dec)))
    if (step === undefined) return undefined
    results.push(step)
  }
  if (c.snapshot === c.calls.length) state = fieldsOf(instance, c.ignore)
  return { results, state }
}
for (const [index, c] of inputs.entries()) {
  if (progress) appendFileSync(progress, `${index}\n`)
  let mod = modules.get(c.module)
  if (!mod) {
    mod = await import(pathToFileURL(c.module).href)
    modules.set(c.module, mod)
  }
  if (c.class) {
    const Class = mod[c.class] ?? mod.default?.[c.class]
    if (typeof Class !== 'function') {
      console.error(`${c.class} is not a class exported by ${c.module}`)
      process.exit(2)
    }
    pinCase(index)
    const run = await runScenario(Class, c)
    if (run === undefined) continue
    lines.push(JSON.stringify({ class: c.class, ctor: c.ctor, calls: c.calls, results: run.results, ...(run.state !== undefined ? { state: run.state } : {}) }))
    continue
  }
  const fn = mod[c.fn] ?? mod.default?.[c.fn]
  if (typeof fn !== 'function') {
    console.error(`${c.fn} is not a function exported by ${c.module}`)
    process.exit(2)
  }
  pinCase(index)
  const args = c.args.map(dec)
  const before = JSON.stringify(encodeArgs(args))
  const stop = captureStdout()
  const result = await callRecord(() => fn(...args))
  const printed = stop()
  if (result === undefined) continue
  const after = changedArgs(before, args)
  // `post`: this line holds what the call changed and printed (`args_after` when an argument
  // changed, `stdout` when it printed), so the port is compared on both.
  lines.push(JSON.stringify({ fn: c.fn, args: c.args, ...result, post: true, ...(after ? { args_after: after } : {}), ...(printed ? { stdout: printed } : {}) }))
}

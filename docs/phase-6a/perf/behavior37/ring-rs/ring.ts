type StateWeights = { IDLE: number; LISTENING: number; THINKING: number; SPEAKING: number; WEB_SEARCH: number; DEEP_RESEARCH: number; CODING: number; VISION_SCAN: number; MEMORY_SYNC: number; EXECUTING_TOOL: number; ALERT: number }
export function calculateRingSpeed(w: StateWeights): number {
  return (
    0.25 * w.IDLE +
    0.6 * w.LISTENING +
    2.4 * w.THINKING +
    0.9 * w.SPEAKING +
    1.15 * w.WEB_SEARCH +
    1.5 * w.DEEP_RESEARCH +
    0.7 * w.CODING +
    0.4 * w.VISION_SCAN +
    1.3 * w.MEMORY_SYNC +
    2.8 * w.EXECUTING_TOOL +
    2.2 * w.ALERT
  )
}

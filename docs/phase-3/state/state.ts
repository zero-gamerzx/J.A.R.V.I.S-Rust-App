type HolographicState = string
const STATE_COLORS = {"IDLE": 1, "LISTENING": 1, "THINKING": 1, "SPEAKING": 1, "WEB_SEARCH": 1, "DEEP_RESEARCH": 1, "CODING": 1, "VISION_SCAN": 1, "MEMORY_SYNC": 1, "EXECUTING_TOOL": 1, "ALERT": 1}
function normalizeStateName(raw: string | null | undefined): HolographicState | null {
  if (!raw || typeof raw !== 'string') return null
  const upper = raw.trim().toUpperCase()

  // Exact match
  if (upper in STATE_COLORS) {
    return upper as HolographicState
  }

  // Aliases from backend events and legacy services
  switch (upper) {
    case 'LISTEN':
    case 'HEARING':
    case 'HEAR':
    case 'WAKE':
    case 'WAKE_WORD':
    case 'WAKE_WORD_DETECTED':
      return 'LISTENING'
    case 'THINK':
    case 'PROCESSING':
    case 'REASONING':
    case 'REASON':
    case 'TRANSCRIBING':
    case 'TRANSCRIBE':
    case 'COMPRESSING':
    case 'COMPRESS':
      return 'THINKING'
    case 'SPEAK':
    case 'TALKING':
    case 'TALK':
      return 'SPEAKING'
    case 'SEARCH':
    case 'WEB':
    case 'BROWSE':
      return 'WEB_SEARCH'
    case 'RESEARCH':
    case 'DEEP':
      return 'DEEP_RESEARCH'
    case 'CODE':
    case 'CODING_TOOL':
      return 'CODING'
    case 'VISION':
    case 'SCAN':
    case 'CAMERA':
      return 'VISION_SCAN'
    case 'MEMORY':
    case 'SYNC':
    case 'RECALL':
      return 'MEMORY_SYNC'
    case 'TOOL':
    case 'EXECUTE':
    case 'EXECUTING':
      return 'EXECUTING_TOOL'
    case 'ERROR':
    case 'WARN':
    case 'WARNING':
    case 'CRITICAL':
      return 'ALERT'
    case 'STANDBY':
    case 'DEFAULT':
      return 'IDLE'
    default:
      return null
  }
}
function classifyToolState(toolName: string | null | undefined): HolographicState {
  if (!toolName || typeof toolName !== 'string') return 'EXECUTING_TOOL'
  const trimmed = toolName.trim()
  if (!trimmed) return 'EXECUTING_TOOL'
  const upper = trimmed.toUpperCase()
  if (upper in STATE_COLORS) {
    return upper as HolographicState
  }
  const tool = trimmed.toLowerCase()

  // 1. DEEP_RESEARCH (checked before WEB_SEARCH to prevent 'gpt_researcher' collision)
  if (
    /^(gpt_researcher|delegate_task|deep_investigate|data_analyzer)/i.test(tool) ||
    /(?:^|[_\W])(deep_research|researcher?|delegate_task|delegate|investigate|investigation|analyzer?|analysis)(?:[_\W]|$)/i.test(tool)
  ) {
    return 'DEEP_RESEARCH'
  }

  // 2. VISION_SCAN (checked early so vision tools aren't misclassified)
  if (
    /^(camera|mediapipe|deepface|vision|agent_s3|windows_mcp_snapshot|lidar)/i.test(tool) ||
    /(?:^|[_\W])(camera|mediapipe|deepface|vision|lidar|face_mesh|depth_scan)(?:[_\W]|$)/i.test(tool)
  ) {
    return 'VISION_SCAN'
  }

  // 3. MEMORY_SYNC (checked before WEB_SEARCH to prevent 'session_search' collision)
  if (
    /^(memory|state_db|session|sqlite|savecorememory|retrievecorememory|savecore|retrievecore|vector_store)/i.test(tool) ||
    /(?:^|[_\W])(memory|state_db|sqlite|savecore|retrievecore|recall|checkpoint|vector_store|vectordb)(?:[_\W]|$)/i.test(tool)
  ) {
    return 'MEMORY_SYNC'
  }

  // 4. WEB_SEARCH
  if (
    /^(crawl4ai|browser_use|\/search|google|web_scrape)/i.test(tool) ||
    /(?:^|[_\W])(search|browse|browser|crawl|crawler|scrape|scraper|google|web)(?:[_\W]|$)/i.test(tool)
  ) {
    return 'WEB_SEARCH'
  }

  // 5. CODING
  if (
    /^(markitdown|code_|terminal_|shell_|bash_|file_edit)/i.test(tool) ||
    /(?:^|[_\W])(markitdown|code|coding|terminal|bash|shell|editor|edit|interpreter|exec_py)(?:[_\W]|$)/i.test(tool)
  ) {
    return 'CODING'
  }

  // 6. Generic Fallback
  return 'EXECUTING_TOOL'
}
export function stateName(raw: string): string { return normalizeStateName(raw) ?? "" }
export function toolName(raw: string): string { return classifyToolState(raw) }
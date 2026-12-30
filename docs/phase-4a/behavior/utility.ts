export function words(text: string): number {
  return text.trim().split(/\s+/).filter((w) => w.length > 0).length
}
export function validNote(title: string, content: string): boolean {
  return !!title.trim() && !!content.trim()
}
export function matches(name: string, search: string): boolean {
  return name.toLowerCase().includes(search.toLowerCase())
}

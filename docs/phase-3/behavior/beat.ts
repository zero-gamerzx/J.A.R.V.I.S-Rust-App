export function calculateCardiacBeat(elapsedTime: number): number {
  const tau = (elapsedTime * 1.18) % 1.0
  const systole = Math.exp(-Math.pow((tau - 0.12) * 14.0, 2))
  const diastole = 0.68 * Math.exp(-Math.pow((tau - 0.3) * 16.0, 2))
  return systole + diastole
}

import { review, requiredLimit } from '../demo/model.js'
import { readLimit } from '../demo/language.js'

// Return a reason as well as a verdict so a retry can teach the relevant rule.
export function check (step, value) {
  if (step === 'inspect') {
    const device = review('compare').rows.find(row => row.id === value)
    if (!device) return 'select'
    return device.state === 'missing' ? 'correct' : 'present'
  }
  if (step === 'verify') {
    if (value === 'playback') return 'runtime'
    if (value === 'blocked') return 'oldBuild'
    if (value !== 'delivery') return 'select'
    return review('verify').exitCode === 0 ? 'correct' : 'blocked'
  }
  if (step !== 'budget') throw new Error('Unknown challenge step')
  const limit = readLimit(value)
  if (limit === null) return 'invalid'
  if (review('size', limit).exitCode !== 0) return 'low'
  return limit === requiredLimit ? 'correct' : 'high'
}

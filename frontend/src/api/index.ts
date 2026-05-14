import type { ExtractionResponse, ApiError } from './types'

const API_BASE = ''

export async function extractDocument(file: File): Promise<ExtractionResponse> {
  const form = new FormData()
  form.append('file', file)

  const res = await fetch(`${API_BASE}/extract`, {
    method: 'POST',
    body: form,
  })

  if (!res.ok) {
    const err: ApiError = await res.json()
    throw new Error(err.error || `extraction failed (${res.status})`)
  }

  return res.json()
}

export async function checkHealth(): Promise<{ status: string; service: string; version: string }> {
  const res = await fetch(`${API_BASE}/health`)
  if (!res.ok) throw new Error('server unreachable')
  return res.json()
}

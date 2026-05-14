export type DocumentFormat = 'pdf' | 'docx' | 'html' | 'txt' | 'markdown'

export interface DocumentMetadata {
  title: string | null
  author: string | null
  page_count: number | null
  file_size_bytes: number
  format: DocumentFormat
}

export interface ExtractionResponse {
  request_id: string
  text: string
  metadata: DocumentMetadata | null
  format: DocumentFormat
  size_bytes: number
}

export interface ApiError {
  error: string
}
